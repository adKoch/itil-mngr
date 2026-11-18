---
covers: []
reviewed: 2026-10-13
---
# Metamodel terms

### record
- meaning: one object the tool holds (an incident, a change, a trait definition …): the base fields plus its traits' fields.
- defined: ADR-004
- retired: `object instance`

### trait
- meaning: a named bundle of fields with their validation that a type uses; the tool's "interface".
- defined: ADR-004; ADR-005
- retired: `interface`, `mixin`

### base trait
- meaning: a trait that ships with the tool; it cannot be removed or altered and may carry behaviour in code.
- defined: ADR-005
- retired: none

### custom trait
- meaning: a trait added at runtime; fields and declared validation only; removing it clears its fields from every record.
- defined: ADR-005; ADR-006
- retired: none

### field
- meaning: a named value of a record, of one field kind; its name is unique among all field names.
- defined: ADR-005
- retired: none

### field kind
- meaning: the fixed set of value kinds in code: text, markdown, number, bool, datetime, enum, user and record references, lists.
- defined: ADR-005
- retired: none

### type
- meaning: a kind of record: a prefix, a workflow, its traits and its `required_on` rules.
- defined: ADR-004
- retired: `object type`

### prefix and key
- meaning: the prefix (`CHG`) belongs to the type; the key (`CHG-12`) is derived from the type and the record's number.
- defined: ADR-004
- retired: none

### event log
- meaning: the append-only list of every change to records, traits and types; automation subscribes to it.
- defined: ADR-006
- retired: none

### workflow
- meaning: the states of a type and the transitions allowed between them; the first state is where a record starts.
- defined: ADR-004
- retired: none

### required_on
- meaning: a type's rule that fields must have a value while a record is in a given state.
- defined: ADR-006
- retired: none

### record id
- meaning: the opaque UUID v7 a record gets in storage and that events and links refer to; not the key (`CHG-12`), so do not call either one "the id" or "the key" loosely.
- defined: ADR-010
- retired: none

### pack
- meaning: a set of base traits, types and views loaded together; the ITIL pack is in every new database, and `itil pack export|import` moves custom traits, types and views as TOML.
- defined: REQ-001 §2.7; ADR-005
- retired: none

### link
- meaning: a named, directed relation between two records (by record id); adding and removing one is logged in the event log.
- defined: ADR-004; REQ-001
- retired: none
