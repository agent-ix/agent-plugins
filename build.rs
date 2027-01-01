use std::{collections::BTreeSet, env, fs, path::Path};

const MACHINE: &str = "spec/machines/publisher-listing/machine.md";
const MODEL: &str = "spec/formal/M73.fsl";

fn variants(text: &str, prefix: &str) -> Vec<String> {
    text.lines()
        .find_map(|line| line.strip_prefix(prefix))
        .expect("pinned formal enum")
        .strip_suffix(" }")
        .expect("formal enum terminator")
        .split(", ")
        .map(str::to_owned)
        .collect()
}

fn main() {
    println!("cargo:rerun-if-changed={MACHINE}");
    println!("cargo:rerun-if-changed={MODEL}");
    let machine = fs::read_to_string(MACHINE).expect("pinned M73 table");
    let model = fs::read_to_string(MODEL).expect("pinned M73 formal model");
    let phases = variants(&model, "enum Phase { ");
    let rules = variants(&model, "enum Rule { ");
    let table = machine
        .split_once("## Transitions\n")
        .expect("M73 transitions")
        .1;
    let rows: Vec<_> = table
        .lines()
        .filter(|line| line.starts_with("| "))
        .skip(1)
        .map(|line| {
            let columns: Vec<_> = line.split('|').map(str::trim).collect();
            assert_eq!(columns.len(), 7, "malformed M73 table row: {line}");
            let [from, to, trigger, guard] = [columns[1], columns[2], columns[3], columns[4]];
            assert!(phases.iter().any(|state| state == from));
            assert!(phases.iter().any(|state| state == to));
            assert!(
                columns[5].is_empty(),
                "M73 table now declares additional emits"
            );
            let rule = match guard {
                "g_e295_activated" => "ClaimRecordedV2".to_owned(),
                "g_e295_removed" => "PublisherRemoveV2".to_owned(),
                _ => guard
                    .strip_prefix("g_")
                    .expect("declared M73 guard")
                    .split('_')
                    .map(|part| {
                        let (first, rest) = part.split_at(1);
                        first.to_ascii_uppercase() + rest
                    })
                    .collect(),
            };
            assert!(rules.contains(&rule), "unimplemented M73 guard {guard}");
            assert!(
                trigger.starts_with('t')
                    && trigger.bytes().all(|value| value.is_ascii_lowercase()
                        || value.is_ascii_digit()
                        || value == b'_')
            );
            (from, to, trigger, rule)
        })
        .collect();
    assert_eq!(rows.len(), 49);
    let mut edges = BTreeSet::new();
    let mut triggers = BTreeSet::new();
    for (from, _, trigger, rule) in &rows {
        assert!(edges.insert((*from, rule)), "ambiguous M73 rule {rule}");
        assert!(triggers.insert(trigger), "duplicate M73 trigger {trigger}");
    }
    assert_eq!(
        rules.len(),
        rows.iter()
            .map(|(_, _, _, rule)| rule)
            .collect::<BTreeSet<_>>()
            .len()
    );
    let mut rust = format!(
        "#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]\npub enum Phase {{ #[default] {}, {} }}\n",
        phases[0],
        phases[1..].join(",")
    );
    rust += &format!(
        "#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub(crate) enum Rule {{ {} }}\n",
        rules.join(",")
    );
    rust += "pub(crate) const ROWS: &[Row] = &[\n";
    for (from, to, trigger, rule) in rows {
        rust += &format!(
            "Row {{ from: Phase::{from}, to: Phase::{to}, id: \"{trigger}\", rule: Rule::{rule} }},\n"
        );
    }
    rust += "];\n";
    fs::write(
        Path::new(&env::var_os("OUT_DIR").expect("OUT_DIR")).join("m73_rows.rs"),
        rust,
    )
    .expect("write generated M73 table");
}
