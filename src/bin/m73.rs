use std::{
    env,
    io::{self, Read},
    path::PathBuf,
    process::ExitCode,
};

use agent_plugins_m73::m73::{
    Controller, Decision, EffectRequest, Id, Ingress, IntentKey, Pin,
    trusted::{HeldOwners, TrustedCatalogue},
};
use serde::{Serialize, de::DeserializeOwned};

const USAGE: &str = "Usage: m73 <baseline|history|candidate|inspect|observe|prepare|drive>\nSet M73_TRUSTED_CHECKOUT to the trusted agent-plugins checkout and M73_DATABASE to its private database.\nSet M73_CANONICAL_IX to the clean archive-checker executable for canonical index validation.\nCommands other than baseline read one JSON request from stdin. A held or refused decision exits 2.";
const MAX_INPUT: u64 = 1_048_576;

fn request<T: DeserializeOwned>() -> Result<T, Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    io::stdin().take(MAX_INPUT + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len())? > MAX_INPUT {
        return Err("M73 request exceeds one MiB".into());
    }
    Ok(serde_json::from_slice(&bytes)?)
}

fn output(value: &impl Serialize) -> Result<(), Box<dyn std::error::Error>> {
    serde_json::to_writer(io::stdout().lock(), value)?;
    println!();
    Ok(())
}

fn configured(name: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(PathBuf::from(
        env::var_os(name).ok_or_else(|| format!("missing {name}"))?,
    ))
}

fn run() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        return Err(USAGE.into());
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    if command == "--help" || command == "-h" {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    if !matches!(
        command.as_str(),
        "baseline" | "history" | "candidate" | "inspect" | "observe" | "prepare" | "drive"
    ) {
        return Err(USAGE.into());
    }
    let mut catalogue = TrustedCatalogue::open(&configured("M73_TRUSTED_CHECKOUT")?)?;
    if command == "baseline" {
        output(catalogue.baseline())?;
        return Ok(ExitCode::SUCCESS);
    }
    if command == "history" {
        output(&catalogue.history(&request::<String>()?)?)?;
        return Ok(ExitCode::SUCCESS);
    }
    if command != "inspect"
        && let Some(path) = env::var_os("M73_CANONICAL_IX")
    {
        catalogue.configure_index_tool(&PathBuf::from(path))?;
    }
    if command == "candidate" {
        output(&catalogue.candidate(&request::<Pin>()?)?)?;
        return Ok(ExitCode::SUCCESS);
    }
    let database = configured("M73_DATABASE")?;
    catalogue.check_store(&database)?;
    let mut owners = catalogue.with_owners(HeldOwners);
    let mut controller = Controller::open(&database)?;
    let result = match command.as_str() {
        "inspect" => {
            let identity = request::<Id>()?;
            if let Some(view) = controller.inspect(&identity)? {
                output(&serde_json::json!({"source": "m73", "publisher": view}))?;
            } else if identity.issuer == "agent-ix/agent-plugins" {
                let history = owners.catalogue().history(&identity.id)?;
                if history.publisher.is_some() || !history.previously_listed.is_empty() {
                    output(&serde_json::json!({"source":"native_catalogue", "history": history}))?;
                } else {
                    output(&serde_json::Value::Null)?;
                }
            } else {
                output(&serde_json::Value::Null)?;
            }
            return Ok(ExitCode::SUCCESS);
        }
        "observe" => controller.observe(&mut owners, &request::<Ingress>()?)?,
        "prepare" => controller.prepare(&mut owners, &request::<EffectRequest>()?)?,
        "drive" => controller.drive(&mut owners, &request::<IntentKey>()?)?,
        _ => return Err(USAGE.into()),
    };
    output(&result)?;
    Ok(match result.result {
        Decision::Held { .. } | Decision::Refused { .. } => ExitCode::from(2),
        _ => ExitCode::SUCCESS,
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
