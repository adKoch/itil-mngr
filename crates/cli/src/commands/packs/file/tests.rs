use kernel::{
    Condition, FieldDefinition, FieldKind, Operand, Query, RecordType, Test, Trait, View, Workflow,
};
use serde_json::json;
use storage::Pack;

use super::{Setup, pack_text, parse_pack};
use crate::pack::{itil_pack, itil_views};

fn read_back(setup: &Setup) -> Setup {
    let text = pack_text(setup).expect("the setup is written as TOML");
    parse_pack(&text).unwrap_or_else(|reason| panic!("{reason}\n{text}"))
}

fn of_pack(pack: Pack) -> Setup {
    Setup {
        pack,
        views: Vec::new(),
    }
}

#[test]
fn the_itil_pack_and_its_default_views_read_back_unchanged() {
    let setup = Setup {
        pack: itil_pack(),
        views: itil_views(),
    };

    assert_eq!(read_back(&setup), setup);
}

#[test]
fn a_view_with_every_part_of_a_query_reads_back_unchanged() {
    let query = Query::new()
        .of_type("item")
        .in_state("new")
        .with(Operand::field("level"), Test::Eq(json!(1.5)))
        .with(Operand::Updated, Test::Lt(json!({ "now": "-7d" })))
        .with_any(vec![
            Condition {
                on: Operand::field("owner"),
                test: Test::Me,
            },
            Condition {
                on: Operand::field("team"),
                test: Test::MyGroups,
            },
        ])
        .tagged("ops")
        .title_containing("disk \"full\"")
        .sorted_descending_by(Operand::Created)
        .limited_to(5);
    let mut view = View::new("odd", "Odd", query);
    view.description = "a view\nover two lines".to_owned();
    let setup = Setup {
        pack: Pack::default(),
        views: vec![view],
    };

    assert_eq!(read_back(&setup), setup);
}

#[test]
fn a_trait_with_every_field_option_reads_back_unchanged() {
    let field = FieldDefinition {
        required: true,
        min: Some(0.5),
        max: Some(10.0),
        values: vec!["low".to_owned(), "high".to_owned()],
        ..FieldDefinition::new("level", FieldKind::List(Box::new(FieldKind::Enum)))
    };
    let workflow = Workflow::chain(&["new", "in review"]);
    let setup = of_pack(Pack {
        traits: vec![Trait::new("rated", "Rated").with_field(field)],
        types: vec![
            RecordType::new("item", "Item", "ITM", workflow).requiring_on("in review", &["level"]),
        ],
    });

    assert_eq!(read_back(&setup), setup);
}

#[test]
fn a_description_that_needs_escapes_reads_back_unchanged() {
    let awkward = "a \"quote\", a \\ backslash,\nnew line, tab\t, delete \u{7f}, bell \u{7}, ü";
    let setup = of_pack(Pack {
        traits: vec![Trait::new("odd", "Odd").with_description(awkward)],
        types: Vec::new(),
    });

    assert_eq!(read_back(&setup), setup);
}

#[test]
fn a_setup_without_views_writes_no_views_key() {
    let text = pack_text(&Setup::default()).unwrap();

    assert!(!text.contains("views"), "{text}");
}

#[test]
fn an_empty_setup_reads_back_empty() {
    assert_eq!(read_back(&Setup::default()), Setup::default());
}
