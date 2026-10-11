use kernel::{TraitLibrary, TypeCatalog};

use super::itil_pack;

#[test]
fn the_kernel_accepts_every_trait_and_type_of_the_pack() {
    let pack = itil_pack();
    let mut library = TraitLibrary::default();
    for base_trait in pack.traits {
        library
            .add_base(base_trait)
            .expect("a pack trait is accepted");
    }
    let mut catalog = TypeCatalog::default();
    for record_type in pack.types {
        catalog
            .add(record_type, &library)
            .expect("a pack type is accepted");
    }
}

#[test]
fn the_pack_has_the_six_approved_types_with_their_prefixes() {
    let prefixes: Vec<(String, String)> = itil_pack()
        .types
        .into_iter()
        .map(|record_type| (record_type.key, record_type.prefix))
        .collect();
    let expected = [
        ("incident", "INC"),
        ("problem", "PRB"),
        ("change", "CHG"),
        ("service_request", "REQ"),
        ("release", "REL"),
        ("task", "TSK"),
    ]
    .map(|(key, prefix)| (key.to_owned(), prefix.to_owned()));
    assert_eq!(prefixes, expected);
}

#[test]
fn every_type_can_be_cancelled_from_each_state_before_its_last_one() {
    for record_type in itil_pack().types {
        let states = &record_type.workflow.states;
        let open_states = &states[..states.len() - 2];
        for state in open_states {
            let cancellable = record_type
                .workflow
                .transitions
                .iter()
                .any(|transition| &transition.from == state && transition.to == "cancelled");
            assert!(
                cancellable,
                "{} cannot be cancelled from {state}",
                record_type.key
            );
        }
    }
}
