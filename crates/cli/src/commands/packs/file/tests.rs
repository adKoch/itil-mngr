use kernel::{FieldDefinition, FieldKind, RecordType, Trait, Workflow};
use storage::Pack;

use super::{pack_text, parse_pack};
use crate::pack::itil_pack;

fn read_back(pack: &Pack) -> Pack {
    let text = pack_text(pack).expect("the pack is written as TOML");
    parse_pack(&text).unwrap_or_else(|reason| panic!("{reason}\n{text}"))
}

#[test]
fn the_itil_pack_reads_back_unchanged() {
    let pack = itil_pack();

    assert_eq!(read_back(&pack), pack);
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
    let pack = Pack {
        traits: vec![Trait::new("rated", "Rated").with_field(field)],
        types: vec![
            RecordType::new("item", "Item", "ITM", workflow).requiring_on("in review", &["level"]),
        ],
    };

    assert_eq!(read_back(&pack), pack);
}

#[test]
fn a_description_that_needs_escapes_reads_back_unchanged() {
    let awkward = "a \"quote\", a \\ backslash,\nnew line, tab\t, delete \u{7f}, bell \u{7}, ü";
    let pack = Pack {
        traits: vec![Trait::new("odd", "Odd").with_description(awkward)],
        types: Vec::new(),
    };

    assert_eq!(read_back(&pack), pack);
}

#[test]
fn an_empty_pack_reads_back_empty() {
    assert_eq!(read_back(&Pack::default()), Pack::default());
}
