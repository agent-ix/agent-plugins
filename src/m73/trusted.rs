//! Read-only Git catalogue evidence and the unconfigured protected-owner boundary.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use serde::Serialize;
use serde_json::Value;

use super::{
    Authority, DispatchClaim, EffectRequest, Error, ErrorCode, Ingress, Owners, Permission,
    ProviderOutcome, Read, VerifiedIngress,
};

/// Immutable working inputs read from official main, independent of a proposed checkout.
#[derive(Clone, Debug, Serialize)]
pub struct CatalogueBaseline {
    pub main: String,
    pub catalogue_blob: String,
    pub index_blob: String,
    pub publisher_count: usize,
    pub listed_entry_count: usize,
}

/// Production composition for this wave. It can read Git and holds every protected owner call.
pub struct TrustedCatalogue {
    repository: PathBuf,
    baseline: CatalogueBaseline,
}

impl TrustedCatalogue {
    /// Read two catalogue objects from the official repository's trusted main ref.
    pub fn open(repository: &Path) -> Result<Self, Error> {
        let repository = repository
            .canonicalize()
            .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
        let top = git(&repository, &["rev-parse", "--show-toplevel"])?;
        if Path::new(top.trim()) != repository {
            return Err(Error::new(
                ErrorCode::Git,
                "select the trusted checkout root",
            ));
        }
        let origin = git(
            &repository,
            &["config", "--local", "--get", "remote.origin.url"],
        )?;
        if !matches!(
            origin.trim(),
            "https://github.com/agent-ix/agent-plugins"
                | "https://github.com/agent-ix/agent-plugins.git"
                | "git@github.com:agent-ix/agent-plugins.git"
                | "ssh://git@github.com/agent-ix/agent-plugins.git"
        ) {
            return Err(Error::new(
                ErrorCode::Git,
                "checkout does not identify the official agent-plugins origin",
            ));
        }
        if git(&repository, &["rev-parse", "--is-shallow-repository"])?.trim() != "false" {
            return Err(Error::new(
                ErrorCode::Git,
                "select a complete checkout for catalogue history",
            ));
        }
        let main = git(
            &repository,
            &["rev-parse", "--verify", "refs/remotes/origin/main^{commit}"],
        )?
        .trim()
        .to_owned();
        let catalogue = format!("{main}:catalog.json");
        let index = format!("{main}:ix-index.json");
        let catalogue_blob = git(&repository, &["rev-parse", "--verify", &catalogue])?
            .trim()
            .to_owned();
        let index_blob = git(&repository, &["rev-parse", "--verify", &index])?
            .trim()
            .to_owned();
        let source = git_json(&repository, &catalogue_blob)?;
        let generated = git_json(&repository, &index_blob)?;
        if source.get("name").and_then(Value::as_str) != Some("agent-ix")
            || generated.get("publisher").and_then(Value::as_str) != Some("agent-ix")
        {
            return Err(Error::new(ErrorCode::Git, "wrong catalogue/index owner"));
        }
        let publishers = source.get("publishers");
        if publishers != generated.get("publishers")
            && (publishers
                .and_then(Value::as_array)
                .is_some_and(|items| !items.is_empty())
                || generated
                    .get("publishers")
                    .and_then(Value::as_array)
                    .is_some_and(|items| !items.is_empty()))
        {
            return Err(Error::new(
                ErrorCode::Git,
                "publisher list differs between catalogue and generated index",
            ));
        }
        let baseline = CatalogueBaseline {
            main,
            catalogue_blob,
            index_blob,
            publisher_count: publishers.and_then(Value::as_array).map_or(0, Vec::len),
            listed_entry_count: generated
                .get("entries")
                .and_then(Value::as_array)
                .ok_or_else(|| Error::new(ErrorCode::Git, "catalogue index entries unavailable"))?
                .len(),
        };
        Ok(Self {
            repository,
            baseline,
        })
    }

    /// Attributes Git facts to the exact immutable catalogue and index blobs.
    pub fn baseline(&self) -> &CatalogueBaseline {
        &self.baseline
    }

    /// Store custody must be configured outside the checkout that supplies evidence.
    pub fn check_store(&self, path: &Path) -> Result<(), Error> {
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .ok_or_else(|| {
                Error::new(ErrorCode::Input, "configure an absolute M73 database path")
            })?;
        if !path.is_absolute() {
            return Err(Error::new(
                ErrorCode::Input,
                "configure an absolute M73 database path",
            ));
        }
        let parent = parent
            .canonicalize()
            .map_err(|error| Error::new(ErrorCode::Input, error.to_string()))?;
        if parent.starts_with(&self.repository)
            || path
                .symlink_metadata()
                .is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            return Err(Error::new(
                ErrorCode::Input,
                "select an operator-owned database outside the trusted and proposed checkouts",
            ));
        }
        Ok(())
    }
}

impl Owners for TrustedCatalogue {
    fn authenticate_ingress(&mut self, _: &Ingress) -> Read<Authority> {
        Read::Unavailable
    }
    fn ingress(&mut self, _: &Ingress) -> Read<VerifiedIngress> {
        Read::Unavailable
    }
    fn permission(&mut self, _: &EffectRequest) -> Read<Permission> {
        Read::Unavailable
    }
    fn read_original(&mut self, _: &DispatchClaim) -> Read<ProviderOutcome> {
        Read::Unavailable
    }
    fn dispatch_if_current(&mut self, _: &DispatchClaim) -> Read<ProviderOutcome> {
        Read::Unavailable
    }
}

fn git(repository: &Path, args: &[&str]) -> Result<String, Error> {
    let output = Command::new("git")
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .arg("--no-replace-objects")
        .arg("-C")
        .arg(repository)
        .args(args)
        .output()
        .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
    if !output.status.success() {
        return Err(Error::new(
            ErrorCode::Git,
            format!("trusted Git read failed: {}", output.status),
        ));
    }
    String::from_utf8(output.stdout).map_err(|error| Error::new(ErrorCode::Git, error.to_string()))
}

fn git_json(repository: &Path, oid: &str) -> Result<Value, Error> {
    serde_json::from_str(&git(repository, &["cat-file", "blob", oid])?)
        .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))
}
