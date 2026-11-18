mod stale;

use kernel::{ExclusiveWindow, TraitLibrary, TypeCatalog, Views};

use super::{itil_pack, itil_views};

/// The pack's traits and types as the kernel accepts them; panics naming the first one refused.
fn accepted_pack() -> (TraitLibrary, TypeCatalog) {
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
    (library, catalog)
}

#[test]
fn the_kernel_accepts_every_trait_and_type_of_the_pack() {
    accepted_pack();
}

#[test]
fn the_kernel_accepts_every_default_view_against_the_pack_types() {
    let (library, catalog) = accepted_pack();
    let mut views = Views::new();

    for view in itil_views() {
        let key = view.key.clone();
        let added = views.add(view, &catalog, &library);
        added.unwrap_or_else(|error| panic!("{key}: {error}"));
    }
}

#[test]
fn the_pack_has_the_approved_types_with_their_prefixes() {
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
        ("resource", "RES"),
        ("reservation", "RSV"),
    ]
    .map(|(key, prefix)| (key.to_owned(), prefix.to_owned()));
    assert_eq!(prefixes, expected);
}

#[test]
fn the_reservation_trait_keeps_reservations_of_one_resource_apart_from_start_to_end() {
    let reservation = itil_pack()
        .traits
        .into_iter()
        .find(|pack_trait| pack_trait.key == "reservation")
        .expect("the pack has a reservation trait");

    let expected = ExclusiveWindow::new(&["resource"], "start", "end");
    assert_eq!(reservation.exclusive, Some(expected));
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

/// The approved list names each workflow as a chain (`new → in_progress → on_hold → resolved → closed`),
/// so every listed state moves to the one after it; `cancelled` is last and not part of the chain.
#[test]
fn every_type_moves_from_each_listed_state_to_the_next_one() {
    for record_type in itil_pack().types {
        let states = &record_type.workflow.states;
        let chain = &states[..states.len() - 1];
        for pair in chain.windows(2) {
            let allowed = record_type
                .workflow
                .transitions
                .iter()
                .any(|transition| transition.from == pair[0] && transition.to == pair[1]);
            assert!(allowed, "{}: {} → {}", record_type.key, pair[0], pair[1]);
        }
    }
}
