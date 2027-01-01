//! Read-only Git catalogue evidence and the unconfigured protected-owner boundary.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    Artifact, Authority, DispatchClaim, EffectRequest, Error, ErrorCode, Event, Facts, HistoryCut,
    Id, Ingress, ListedRelease, Owners, Permission, Pin, ProviderOutcome, Read, Release,
    ReviewCustody, ReviewQuery, VerifiedIngress,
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
    index_tool: Option<PathBuf>,
}

/// M73's local Git authority combined with separately configured owner readbacks.
pub struct CatalogueOwners<O> {
    catalogue: TrustedCatalogue,
    owners: O,
    checked: Option<CheckedSubmission>,
}

struct CheckedSubmission {
    original: Ingress,
    proof: Id,
    history: HistoryCut,
    publisher: Option<NativePublisher>,
}

/// Default CLI owner boundary before protected providers are qualified.
pub struct HeldOwners;

/// Native claim facts read from the immutable catalogue and publisher record.
#[derive(Clone, Debug, Serialize)]
pub struct NativePublisher {
    pub name: String,
    pub repository: String,
    pub account_id: String,
    pub claim: String,
    pub proof: String,
    pub state: String,
    pub record_blob: String,
}

/// Original native withdrawal record with exact digests and a monotonic revision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NativeWithdrawal {
    pub module: String,
    pub version: String,
    pub digests: BTreeSet<String>,
    pub status: String,
    pub reason: String,
    pub replacement: Option<String>,
    pub revision: u64,
}

/// Catalogue evidence bounded by the authoritative main cut.
#[derive(Clone, Debug, Serialize)]
pub struct NativeHistory {
    pub main: String,
    pub publisher: Option<NativePublisher>,
    pub current: BTreeSet<Release>,
    pub previously_listed: BTreeSet<Release>,
    pub withdrawals: Vec<NativeWithdrawal>,
}

/// Locally checked part of a candidate pin. External proof and review remain independent.
#[derive(Clone, Debug, Serialize)]
pub struct NativeCandidate {
    pub catalogue_base: String,
    pub head: String,
    pub catalogue_blob: String,
    pub index_blob: String,
    pub release: Release,
}

#[derive(Deserialize)]
struct PublisherIndexRecord {
    name: String,
    repository: String,
}

fn required_text<'a>(input: &'a Value, key: &str) -> Result<&'a str, Error> {
    input
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            Error::new(
                ErrorCode::Git,
                format!("catalogue field unavailable: {key}"),
            )
        })
}

fn namespace_valid(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn object_id(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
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
        if publisher_index(&source)? != publisher_index(&generated)? {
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
            index_tool: None,
        })
    }

    /// Configure the trusted, local ix executable pinned by the existing archive checker.
    /// The candidate supplies only Git blobs and never selects a program to execute.
    pub fn configure_index_tool(&mut self, executable: &Path) -> Result<(), Error> {
        if !executable.is_absolute() {
            return Err(Error::new(
                ErrorCode::Input,
                "configure an absolute path to the trusted ix executable",
            ));
        }
        let executable = executable
            .canonicalize()
            .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
        if !executable.is_file() || executable.starts_with(&self.repository) {
            return Err(Error::new(
                ErrorCode::Input,
                "keep the trusted ix executable outside the catalogue checkout",
            ));
        }
        let checker = self.blob(&self.baseline.main, "scripts/review_modules.py")?;
        let source = git(&self.repository, &["cat-file", "blob", &checker])?;
        let mut pins = source.lines().filter_map(|line| {
            line.strip_prefix("IX_REVISION = \"")
                .and_then(|rest| rest.strip_suffix('"'))
        });
        let revision = pins
            .next()
            .filter(|revision| object_id(revision))
            .filter(|_| pins.next().is_none())
            .ok_or_else(|| {
                Error::new(
                    ErrorCode::Git,
                    "archive checker does not declare one trusted ix revision",
                )
            })?;
        let workspace =
            tempfile::tempdir().map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
        let version = run_ix(&executable, workspace.path(), &["version", "--json"])?;
        let version: Value = serde_json::from_slice(&version)
            .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
        if version.get("revision").and_then(Value::as_str) != Some(revision)
            || version.get("source_state").and_then(Value::as_str) != Some("clean")
        {
            return Err(Error::new(
                ErrorCode::Git,
                "ix does not match the clean archive-checker revision",
            ));
        }
        self.index_tool = Some(executable);
        Ok(())
    }

    /// Provide an independent, trusted owner adapter while retaining local Git validation.
    pub fn with_owners<O: Owners>(self, owners: O) -> CatalogueOwners<O> {
        CatalogueOwners {
            catalogue: self,
            owners,
            checked: None,
        }
    }

    /// Attributes Git facts to the exact immutable catalogue and index blobs.
    pub fn baseline(&self) -> &CatalogueBaseline {
        &self.baseline
    }

    fn blob(&self, revision: &str, path: &str) -> Result<String, Error> {
        let qualified = format!("{revision}:{path}");
        Ok(
            git(&self.repository, &["rev-parse", "--verify", &qualified])?
                .trim()
                .to_owned(),
        )
    }

    fn object(&self, revision: &str, path: &str) -> Result<Value, Error> {
        git_json(&self.repository, &self.blob(revision, path)?)
    }

    /// Read the publisher record independently of any claims in the M73 store.
    pub fn publisher(&self, name: &str) -> Result<Option<NativePublisher>, Error> {
        if !namespace_valid(name) {
            return Err(Error::new(ErrorCode::Input, "invalid publisher name"));
        }
        let source = git_json(&self.repository, &self.baseline.catalogue_blob)?;
        let records = publisher_index(&source)?;
        let Some(repository) = records.get(name) else {
            let path = format!("publishers/{name}.md");
            if !git(
                &self.repository,
                &["log", "-1", "--format=%H", &self.baseline.main, "--", &path],
            )?
            .trim()
            .is_empty()
            {
                return Err(Error::new(
                    ErrorCode::Git,
                    "catalogue omitted a historical publisher record",
                ));
            }
            return Ok(None);
        };
        let blob = self.blob(&self.baseline.main, &format!("publishers/{name}.md"))?;
        let text = git(&self.repository, &["cat-file", "blob", &blob])?;
        publisher_record(name, repository, blob, &text).map(Some)
    }

    /// Read all releases ever listed in this namespace, with current and withdrawn custody.
    pub fn history(&self, name: &str) -> Result<NativeHistory, Error> {
        if !namespace_valid(name) {
            return Err(Error::new(ErrorCode::Input, "invalid publisher name"));
        }
        let publisher = self.publisher(name)?;
        let source = git_json(&self.repository, &self.baseline.catalogue_blob)?;
        let generated = git_json(&self.repository, &self.baseline.index_blob)?;
        let namespace = format!("{name}/");
        let select = |items: BTreeSet<Release>| {
            items
                .into_iter()
                .filter(|item| item.module.starts_with(&namespace))
                .collect::<BTreeSet<_>>()
        };
        let current = select(index_releases(&generated)?);
        if current != select(source_releases(&source)?) {
            return Err(Error::new(
                ErrorCode::Git,
                "current published release differs between source and index",
            ));
        }
        let changes = git(
            &self.repository,
            &[
                "log",
                "--first-parent",
                "--format=%H",
                &self.baseline.main,
                "--",
                "ix-index.json",
            ],
        )?;
        let mut previously_listed = current.clone();
        for commit in changes.lines() {
            if !object_id(commit) {
                return Err(Error::new(
                    ErrorCode::Git,
                    "invalid catalogue history commit",
                ));
            }
            previously_listed.extend(select(index_releases(
                &self.object(commit, "ix-index.json")?,
            )?));
        }
        let withdrawals = withdrawals(&source, name, &previously_listed)?;
        if withdrawals != self::withdrawals(&generated, name, &previously_listed)? {
            return Err(Error::new(
                ErrorCode::Git,
                "withdrawal history differs between source and index",
            ));
        }
        Ok(NativeHistory {
            main: self.baseline.main.clone(),
            publisher,
            current,
            previously_listed,
            withdrawals,
        })
    }

    /// Validate native catalogue scope, history and exact source/index pin before owner review.
    pub fn candidate(&self, pin: &Pin) -> Result<NativeCandidate, Error> {
        self.evaluate_candidate(pin).map(|(candidate, _)| candidate)
    }

    fn evaluate_candidate(&self, pin: &Pin) -> Result<(NativeCandidate, NativeHistory), Error> {
        if !pin.valid() {
            return Err(Error::new(ErrorCode::Input, "invalid candidate pin"));
        }
        self.check_candidate_base(pin)?;
        self.check_candidate_head(pin)?;
        let catalogue_blob = self.blob(&pin.head, "catalog.json")?;
        let index_blob = self.blob(&pin.head, "ix-index.json")?;
        if catalogue_blob != pin.manifest_tree || index_blob != pin.index_tree {
            return Err(Error::new(
                ErrorCode::NativeConflict,
                "candidate manifest or index differs from the pin",
            ));
        }
        let source = candidate_json(&self.repository, &catalogue_blob)?;
        let generated = candidate_json(&self.repository, &index_blob)?;
        self.verify_index(&catalogue_blob, &index_blob)?;
        let (publisher, _) = pin
            .release
            .module
            .split_once('/')
            .ok_or_else(|| Error::new(ErrorCode::Input, "invalid module identity"))?;
        let history = self.history(publisher)?;
        if publisher != "agent-ix"
            && !history
                .publisher
                .as_ref()
                .is_some_and(|record| record.state == "active")
        {
            return Err(Error::new(
                ErrorCode::NativeConflict,
                "candidate has no active publisher record on main",
            ));
        }
        if history.previously_listed.iter().any(|item| {
            item.module == pin.release.module
                && item.version == pin.release.version
                && item != &pin.release
        }) {
            return Err(Error::new(
                ErrorCode::NativeConflict,
                "candidate substituted a historical release digest",
            ));
        }
        if history.withdrawals.iter().any(|withdrawal| {
            withdrawal.module == pin.release.module
                && withdrawal.status != "lifted"
                && (withdrawal.version == pin.release.version
                    || pin
                        .release
                        .artifacts
                        .iter()
                        .any(|artifact| withdrawal.digests.contains(&artifact.digest)))
        }) {
            return Err(Error::new(
                ErrorCode::NativeConflict,
                "candidate version or digest is withdrawn",
            ));
        }
        let before = git_json(&self.repository, &self.baseline.catalogue_blob)?;
        let previous = source_releases(&before)?;
        let checked = source_releases(&source).map_err(verified_native_conflict)?;
        if checked != index_releases(&generated).map_err(verified_native_conflict)?
            || !checked.contains(&pin.release)
        {
            return Err(Error::new(
                ErrorCode::NativeConflict,
                "candidate and generated index do not publish the exact release",
            ));
        }
        if publisher != "agent-ix" {
            let changed = git(
                &self.repository,
                &[
                    "diff",
                    "--no-ext-diff",
                    "--name-only",
                    &pin.base,
                    &pin.head,
                    "--",
                ],
            )?;
            let same_scope =
                before
                    .as_object()
                    .zip(source.as_object())
                    .is_some_and(|(before, after)| {
                        before
                            .keys()
                            .chain(after.keys())
                            .filter(|key| !matches!(key.as_str(), "plugins" | "modules"))
                            .all(|key| before.get(key) == after.get(key))
                    });
            if !same_scope
                || changed
                    .lines()
                    .any(|path| !matches!(path, "catalog.json" | "ix-index.json"))
                || previous
                    .symmetric_difference(&checked)
                    .any(|release| release.module != pin.release.module)
                || !same_other_entries(&before, &source, &pin.release.module)
            {
                return Err(Error::new(
                    ErrorCode::NativeConflict,
                    "candidate changed another catalogue scope",
                ));
            }
        }
        Ok((
            NativeCandidate {
                catalogue_base: pin.base.clone(),
                head: pin.head.clone(),
                catalogue_blob,
                index_blob,
                release: pin.release.clone(),
            },
            history,
        ))
    }

    fn current_main(&self) -> Result<String, Error> {
        let current = git(
            &self.repository,
            &["rev-parse", "--verify", "refs/remotes/origin/main^{commit}"],
        )?;
        Ok(current.trim().to_owned())
    }

    fn check_current_main(&self) -> Result<(), Error> {
        if self.current_main()? != self.baseline.main {
            return Err(advanced_catalogue());
        }
        Ok(())
    }

    fn check_candidate_base(&self, pin: &Pin) -> Result<(), Error> {
        let current = self.current_main()?;
        if pin.base != current {
            return Err(Error::new(
                ErrorCode::NativeConflict,
                "stale trusted catalogue base",
            ));
        }
        if current != self.baseline.main {
            return Err(advanced_catalogue());
        }
        Ok(())
    }

    fn check_candidate_head(&self, pin: &Pin) -> Result<(), Error> {
        if git(&self.repository, &["cat-file", "-t", &pin.head])?.trim() != "commit" {
            return Err(Error::new(
                ErrorCode::NativeConflict,
                "candidate head is not a commit",
            ));
        }
        let status = git_output(
            &self.repository,
            &["merge-base", "--is-ancestor", &pin.base, &pin.head],
        )?
        .status;
        match status.code() {
            Some(0) => Ok(()),
            Some(1) => Err(Error::new(
                ErrorCode::NativeConflict,
                "trusted catalogue base is not an ancestor of candidate head",
            )),
            _ => Err(Error::new(
                ErrorCode::Git,
                format!("trusted Git ancestry read failed: {status}"),
            )),
        }
    }

    fn verify_index(&self, source: &str, proposed: &str) -> Result<(), Error> {
        let executable = self
            .index_tool
            .as_ref()
            .ok_or_else(|| Error::new(ErrorCode::Git, "canonical index checker is unavailable"))?;
        let work =
            tempfile::tempdir().map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
        let catalogue = git(&self.repository, &["cat-file", "blob", source])?;
        let proposed = git(&self.repository, &["cat-file", "blob", proposed])?;
        fs::write(work.path().join("catalog.json"), catalogue)
            .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
        run_ix(
            executable,
            work.path(),
            &[
                "marketplace",
                "index",
                "catalog.json",
                "--from-source-list",
                "--output-dir",
                ".",
            ],
        )?;
        let actual = fs::read(work.path().join("ix-index.json"))
            .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
        if actual != proposed.as_bytes() {
            return Err(Error::new(
                ErrorCode::NativeConflict,
                "candidate index differs from canonical catalogue projection",
            ));
        }
        Ok(())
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

impl<O: Owners> CatalogueOwners<O> {
    /// Access native history and candidate readbacks without granting an effect.
    pub fn catalogue(&self) -> &TrustedCatalogue {
        &self.catalogue
    }

    fn check_submission(&self, input: &Ingress, pin: &Pin) -> Read<CheckedSubmission> {
        let Some(entry) = input.scope.entry.as_ref() else {
            return Read::Conflicting;
        };
        let (candidate, history) = match native_read(self.catalogue.evaluate_candidate(pin)) {
            Read::Verified(value) => value,
            Read::Unavailable => return Read::Unavailable,
            Read::Conflicting => return Read::Conflicting,
        };
        let issuer = "agent-ix/agent-plugins";
        let reference = Id {
            issuer: issuer.into(),
            id: format!("history:{}:{}", history.main, pin.release.module),
        };
        let releases = history
            .previously_listed
            .into_iter()
            .filter(|item| item.module == pin.release.module)
            .map(|release| ListedRelease {
                entry: entry.clone(),
                release,
            })
            .collect();
        let proof = Id {
            issuer: issuer.into(),
            id: format!(
                "candidate:{}:{}:{}:{}",
                candidate.catalogue_base,
                candidate.head,
                candidate.catalogue_blob,
                candidate.index_blob
            ),
        };
        Read::Verified(CheckedSubmission {
            original: input.clone(),
            proof,
            history: HistoryCut {
                reference,
                catalogue_revision: history.main,
                releases,
            },
            publisher: history.publisher,
        })
    }

    fn check_review_effect(&self, request: &EffectRequest) -> Read<()> {
        let pin = match &request.effect {
            super::Effect::RequestReview { pin }
            | super::Effect::SupersedeReview {
                replacement: pin, ..
            } => pin,
            _ => return Read::Verified(()),
        };
        if self.checked.as_ref().is_some_and(|checked| checked.original.request == request.original
            && checked.original.scope == request.scope && matches!(&checked.original.event, Event::E296 { pin: selected } if selected == pin))
        {
            return native_read(self.catalogue.check_candidate_base(pin));
        }
        native_read(self.catalogue.candidate(pin).map(|_| ()))
    }
}

impl<O: Owners> Owners for CatalogueOwners<O> {
    fn authenticate_ingress(&mut self, input: &Ingress) -> Read<Authority> {
        self.owners.authenticate_ingress(input)
    }

    fn current_ingress(&mut self, input: &Ingress) -> Read<()> {
        self.checked = None;
        match &input.event {
            Event::E294 { name, .. } => {
                let publisher = self
                    .catalogue
                    .check_current_main()
                    .and_then(|()| self.catalogue.publisher(name));
                match native_read(publisher) {
                    Read::Verified(None) => {}
                    Read::Verified(Some(_)) | Read::Conflicting => return Read::Conflicting,
                    Read::Unavailable => return Read::Unavailable,
                }
            }
            Event::E296 { pin } => match self.check_submission(input, pin) {
                Read::Verified(checked) => self.checked = Some(checked),
                Read::Unavailable => return Read::Unavailable,
                Read::Conflicting => return Read::Conflicting,
            },
            _ => {}
        }
        self.owners.current_ingress(input)
    }

    fn ingress(&mut self, input: &Ingress) -> Read<VerifiedIngress> {
        let Event::E296 { pin } = &input.event else {
            return self.owners.ingress(input);
        };
        let checked = match self.checked.as_ref() {
            Some(checked) if checked.original == *input => checked,
            _ => return Read::Unavailable,
        };
        match native_read(self.catalogue.check_candidate_base(pin)) {
            Read::Verified(()) => {}
            Read::Unavailable => return Read::Unavailable,
            Read::Conflicting => return Read::Conflicting,
        }
        let mut verified = match self.owners.ingress(input) {
            Read::Verified(verified) => verified,
            other => return other,
        };
        let Facts::Submission {
            pin: owner_pin,
            owner,
            checked_scope,
            history,
            ..
        } = &mut verified.facts
        else {
            return Read::Conflicting;
        };
        if verified.original != *input
            || owner_pin != pin
            || owner.source != pin.source
            || checked
                .publisher
                .as_ref()
                .is_some_and(|record| record.account_id != owner.account.id)
        {
            return Read::Conflicting;
        }
        *checked_scope = checked.proof.clone();
        *history = checked.history.clone();
        verified
            .evidence
            .extend([checked.proof.clone(), checked.history.reference.clone()]);
        Read::Verified(verified)
    }

    fn permission(&mut self, request: &EffectRequest) -> Read<Permission> {
        match self.check_review_effect(request) {
            Read::Verified(()) => self.owners.permission(request),
            Read::Unavailable => Read::Unavailable,
            Read::Conflicting => Read::Conflicting,
        }
    }

    fn reconcile_or_fence(&mut self, claim: &DispatchClaim) -> Read<ProviderOutcome> {
        self.owners.reconcile_or_fence(claim)
    }

    fn review_custody(&mut self, query: &ReviewQuery) -> Read<ReviewCustody> {
        self.owners.review_custody(query)
    }

    fn dispatch_if_current(&mut self, claim: &DispatchClaim) -> Read<ProviderOutcome> {
        match self.check_review_effect(&claim.permission.request) {
            Read::Verified(()) => self.owners.dispatch_if_current(claim),
            Read::Unavailable => Read::Unavailable,
            Read::Conflicting => Read::Conflicting,
        }
    }
}

impl Owners for HeldOwners {
    fn authenticate_ingress(&mut self, _: &Ingress) -> Read<Authority> {
        Read::Unavailable
    }
    fn ingress(&mut self, _: &Ingress) -> Read<VerifiedIngress> {
        Read::Unavailable
    }
    fn permission(&mut self, _: &EffectRequest) -> Read<Permission> {
        Read::Unavailable
    }
    fn reconcile_or_fence(&mut self, _: &DispatchClaim) -> Read<ProviderOutcome> {
        Read::Unavailable
    }
    fn review_custody(&mut self, _: &super::ReviewQuery) -> Read<super::ReviewCustody> {
        Read::Unavailable
    }
    fn dispatch_if_current(&mut self, _: &DispatchClaim) -> Read<ProviderOutcome> {
        Read::Unavailable
    }
}

fn run_ix(executable: &Path, cwd: &Path, args: &[&str]) -> Result<Vec<u8>, Error> {
    let result = Command::new(executable)
        .current_dir(cwd)
        .env_clear()
        .env("HOME", cwd)
        .env("PATH", "/usr/bin:/bin")
        .env("IX_OFFICIAL_CATALOG", "off")
        .env("IX_UPDATE_CHECK", "false")
        .stdin(Stdio::null())
        .args(args)
        .output()
        .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?;
    if !result.status.success() {
        return Err(Error::new(
            ErrorCode::Git,
            format!("trusted ix check failed: {}", result.status),
        ));
    }
    Ok(result.stdout)
}

fn native_read<T>(result: Result<T, Error>) -> Read<T> {
    match result {
        Ok(value) => Read::Verified(value),
        Err(error) if matches!(error.code, ErrorCode::Input | ErrorCode::NativeConflict) => {
            Read::Conflicting
        }
        Err(_) => Read::Unavailable,
    }
}

fn advanced_catalogue() -> Error {
    Error::new(
        ErrorCode::Git,
        "trusted catalogue main moved during evidence collection",
    )
}

fn git_output(repository: &Path, args: &[&str]) -> Result<Output, Error> {
    Command::new("git")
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
        .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))
}

fn git(repository: &Path, args: &[&str]) -> Result<String, Error> {
    let output = git_output(repository, args)?;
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

fn candidate_json(repository: &Path, oid: &str) -> Result<Value, Error> {
    let bytes = git_output(repository, &["cat-file", "blob", oid])?;
    if !bytes.status.success() {
        return Err(Error::new(
            ErrorCode::Git,
            format!("trusted Git blob read failed: {}", bytes.status),
        ));
    }
    serde_json::from_slice(&bytes.stdout)
        .map_err(|error| Error::new(ErrorCode::NativeConflict, error.to_string()))
}

fn verified_native_conflict(error: Error) -> Error {
    Error::new(ErrorCode::NativeConflict, error.message)
}

fn publisher_index(document: &Value) -> Result<BTreeMap<String, String>, Error> {
    let records: Vec<PublisherIndexRecord> = document
        .get("publishers")
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?
        .unwrap_or_default();
    let mut indexed = BTreeMap::new();
    for record in records {
        if !namespace_valid(&record.name)
            || !record.repository.starts_with("https://github.com/")
            || indexed.insert(record.name, record.repository).is_some()
        {
            return Err(Error::new(
                ErrorCode::Git,
                "invalid or duplicate catalogue publisher listing",
            ));
        }
    }
    Ok(indexed)
}

fn publisher_record(
    name: &str,
    repository: &str,
    record_blob: String,
    text: &str,
) -> Result<NativePublisher, Error> {
    let invalid = || {
        Error::new(
            ErrorCode::Git,
            "invalid or inconsistent publisher record on trusted main",
        )
    };
    if text.lines().next() != Some(format!("# {name}").as_str()) {
        return Err(invalid());
    }
    let mut rows = text
        .lines()
        .filter(|line| line.trim_start().starts_with('|'));
    if rows.next() != Some("| Field | Value |") || rows.next() != Some("|---|---|") {
        return Err(invalid());
    }
    let mut fields = BTreeMap::new();
    for expected in [
        "GitHub account",
        "Account ID",
        "Repository",
        "Claim",
        "Proof",
        "Accepted",
        "State",
    ] {
        let row = rows
            .next()
            .and_then(|row| row.strip_prefix("| "))
            .and_then(|row| row.strip_suffix(" |"))
            .and_then(|row| row.split_once(" | "))
            .ok_or_else(invalid)?;
        if row.0 != expected || row.1.is_empty() || row.1.contains('|') || row.1.trim() != row.1 {
            return Err(invalid());
        }
        fields.insert(row.0, row.1);
    }
    let account = fields["GitHub account"];
    let account_id = fields["Account ID"];
    let claim = fields["Claim"];
    let proof = fields["Proof"];
    let accepted = fields["Accepted"];
    let state = fields["State"];
    if rows.next().is_some()
        || fields["Repository"] != repository
        || !repository
            .strip_prefix("https://github.com/")
            .and_then(|path| path.split_once('/'))
            .is_some_and(|(owner, repo)| {
                owner.eq_ignore_ascii_case(account)
                    && !repo.is_empty()
                    && repo.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')
                    })
            })
        || account_id
            .parse::<u64>()
            .ok()
            .filter(|account| *account > 0)
            .is_none()
        || !claim
            .strip_prefix("https://github.com/agent-ix/agent-plugins/pull/")
            .and_then(|id| id.parse::<u64>().ok())
            .is_some_and(|id| id > 0)
        || !proof
            .strip_prefix(repository)
            .and_then(|path| path.strip_prefix("/blob/"))
            .and_then(|path| path.strip_suffix("/ix-publisher.txt"))
            .is_some_and(object_id)
        || !accepted.split_once(" by ").is_some_and(|(date, reviewer)| {
            date.len() == 10 && !reviewer.is_empty() && !reviewer.contains(char::is_whitespace)
        })
        || !matches!(state, "active" | "left")
    {
        return Err(invalid());
    }
    Ok(NativePublisher {
        name: name.into(),
        repository: repository.into(),
        account_id: account_id.into(),
        claim: claim.into(),
        proof: proof.into(),
        state: state.into(),
        record_blob,
    })
}

fn native_release(module: String, published: &Value) -> Result<Release, Error> {
    let invalid = || {
        Error::new(
            ErrorCode::Git,
            "invalid release coordinates in catalogue data",
        )
    };
    let version = required_text(published, "version")?.into();
    let mut artifacts = BTreeSet::new();
    let mut platforms = BTreeSet::new();
    for value in published
        .pointer("/release/artifacts")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?
    {
        let platform = required_text(value, "platform")?;
        let digest = required_text(value, "digest")?;
        if !platforms.insert(platform)
            || !digest.strip_prefix("sha256:").is_some_and(|digest| {
                digest.len() == 64
                    && digest
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            })
        {
            return Err(invalid());
        }
        artifacts.insert(Artifact {
            platform: platform.into(),
            digest: digest.into(),
        });
    }
    if artifacts.is_empty() {
        return Err(invalid());
    }
    Ok(Release {
        module,
        version,
        artifacts,
    })
}

fn index_releases(document: &Value) -> Result<BTreeSet<Release>, Error> {
    let default = required_text(document, "publisher")?;
    let entries = document
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::new(ErrorCode::Git, "catalogue index releases unavailable"))?;
    let mut releases = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for entry in entries {
        let Some(_) = entry.get("release") else {
            continue;
        };
        let publisher = entry
            .get("publisher")
            .and_then(Value::as_str)
            .unwrap_or(default);
        let module = format!("{publisher}/{}", required_text(entry, "name")?);
        let release = native_release(module, entry)?;
        if !keys.insert((release.module.clone(), release.version.clone())) {
            return Err(Error::new(ErrorCode::Git, "duplicate index release"));
        }
        releases.insert(release);
    }
    Ok(releases)
}

fn source_releases(document: &Value) -> Result<BTreeSet<Release>, Error> {
    let mut releases = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for entry in ["plugins", "modules"]
        .into_iter()
        .filter_map(|field| document.get(field).and_then(Value::as_array))
        .flatten()
    {
        let Some(ix) = entry.get("ix") else {
            continue;
        };
        let publisher = ix
            .get("publisher")
            .and_then(Value::as_str)
            .unwrap_or("agent-ix");
        let module = format!("{publisher}/{}", required_text(ix, "module")?);
        if !keys.insert(module.clone()) {
            return Err(Error::new(ErrorCode::Git, "duplicate catalogue module"));
        }
        if let Some(published) = ix.get("published") {
            releases.insert(native_release(module, published)?);
        }
    }
    Ok(releases)
}

fn same_other_entries(before: &Value, after: &Value, selected: &str) -> bool {
    fn filtered<'a>(entries: Option<&'a Value>, selected: &str) -> Vec<&'a Value> {
        entries
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|entry| {
                let publisher = entry
                    .pointer("/ix/publisher")
                    .and_then(Value::as_str)
                    .unwrap_or("agent-ix");
                entry
                    .pointer("/ix/module")
                    .and_then(Value::as_str)
                    .is_none_or(|module| format!("{publisher}/{module}") != selected)
            })
            .collect()
    }
    ["plugins", "modules"]
        .into_iter()
        .all(|field| filtered(before.get(field), selected) == filtered(after.get(field), selected))
}

fn withdrawals(
    document: &Value,
    name: &str,
    history: &BTreeSet<Release>,
) -> Result<Vec<NativeWithdrawal>, Error> {
    let mut results: Vec<NativeWithdrawal> = document
        .get("withdrawals")
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| Error::new(ErrorCode::Git, error.to_string()))?
        .unwrap_or_default();
    results.retain(|record| {
        record
            .module
            .split_once('/')
            .is_some_and(|(namespace, _)| namespace == name)
    });
    results
        .sort_by(|left, right| (&left.module, &left.version).cmp(&(&right.module, &right.version)));
    let mut keys = BTreeSet::new();
    for record in &results {
        let listed: BTreeSet<_> = history
            .iter()
            .filter(|release| release.module == record.module && release.version == record.version)
            .flat_map(|release| {
                release
                    .artifacts
                    .iter()
                    .map(|artifact| artifact.digest.clone())
            })
            .collect();
        if record.revision == 0
            || record.reason.trim().is_empty()
            || !matches!(record.status.as_str(), "advisory" | "blocked" | "lifted")
            || listed.is_empty()
            || listed != record.digests
            || !keys.insert((&record.module, &record.version))
        {
            return Err(Error::new(
                ErrorCode::Git,
                "withdrawal does not bind an exact historical release",
            ));
        }
    }
    Ok(results)
}
