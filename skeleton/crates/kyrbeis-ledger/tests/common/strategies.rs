#![allow(dead_code)]
//! Proptest strategies for the journal tests.

use super::{Model, PlainWrite, TABLES, UNKNOWN_TABLE};
use proptest::prelude::*;
use serde_json::{Map, Value};

const MAX_SAFE: i64 = 9_007_199_254_740_991;

/// One of three table names, so tables repeat across writes.
pub fn arb_table() -> impl Strategy<Value = String> {
    (0..TABLES.len()).prop_map(|i| TABLES[i].to_string())
}

/// Index 0 to 3 mapped to a lowercase UUID, so documents repeat.
pub fn arb_doc() -> impl Strategy<Value = String> {
    (0u8..4).prop_map(|i| format!("01920000-0000-7000-8000-00000000000{i}"))
}

/// JSON with string and integer leaves (integers below 2^53), no floats.
pub fn arb_data() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        (-MAX_SAFE..=MAX_SAFE).prop_map(Value::from),
        "[a-zA-Z0-9 _-]{0,12}".prop_map(Value::String),
    ];
    leaf.prop_recursive(2, 16, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
            prop::collection::btree_map("[a-z]{1,6}", inner, 0..4).prop_map(|m| {
                let o: Map<String, Value> = m.into_iter().collect();
                Value::Object(o)
            }),
        ]
    })
}

/// Data holding at least one float, for JRN-9.3.
pub fn arb_float_data() -> impl Strategy<Value = Value> {
    (-1_000_000i64..1_000_000).prop_map(|i| {
        let mut o = Map::new();
        o.insert("f".to_string(), Value::from(i as f64 + 0.5));
        Value::Object(o)
    })
}

fn arb_meta() -> impl Strategy<Value = (String, Option<String>, String)> {
    (
        "[a-z]{1,8}",
        prop::option::of("[a-z ]{1,10}"),
        Just("2026-11-01T00:00:00Z".to_string()),
    )
}

/// A write whose `expected_version` is correct, wrong or absent, given the model state.
pub fn arb_write(model: &Model) -> impl Strategy<Value = PlainWrite> {
    let current = model.current.clone();
    (
        arb_table(),
        arb_doc(),
        prop::bool::weighted(0.8),
        arb_data(),
        arb_meta(),
        0u8..3,
    )
        .prop_map(
            move |(table, doc, is_put, data, (actor, reason, at), pick)| {
                let state = current.get(&(table.clone(), doc.clone())).copied();
                let expected_version = match (pick, state) {
                    (0 | 1, Some((v, _))) => Some(v),
                    (0 | 1, None) => None,
                    (_, Some((v, _))) => Some(v + 1),
                    (_, None) => Some(0),
                };
                PlainWrite {
                    table,
                    document_id: doc,
                    expected_version,
                    data: if is_put { Some(data) } else { None },
                    actor,
                    reason,
                    at,
                }
            },
        )
}

/// A fault injected into a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Empty,
    Duplicate,
    UnknownTable,
    WrongVersion,
    FloatData,
}

pub fn arb_fault() -> impl Strategy<Value = Option<Fault>> {
    prop_oneof![
        3 => Just(None),
        1 => Just(Some(Fault::Empty)),
        1 => Just(Some(Fault::Duplicate)),
        1 => Just(Some(Fault::UnknownTable)),
        1 => Just(Some(Fault::WrongVersion)),
        1 => Just(Some(Fault::FloatData)),
    ]
}

/// 1 to 5 writes with an optional injected fault. Use `Model::expected_error`
/// for the verdict; the fault only makes failures likely, it does not decide them.
pub fn arb_block(model: &Model) -> impl Strategy<Value = Vec<PlainWrite>> {
    (
        prop::collection::vec(arb_write(model), 1..=5),
        arb_fault(),
        arb_float_data(),
    )
        .prop_map(|(mut writes, fault, float)| {
            match fault {
                None => {}
                Some(Fault::Empty) => writes.clear(),
                Some(Fault::Duplicate) => {
                    let first = writes[0].clone();
                    writes.push(first);
                }
                Some(Fault::UnknownTable) => writes[0].table = UNKNOWN_TABLE.to_string(),
                Some(Fault::WrongVersion) => {
                    writes[0].expected_version =
                        Some(writes[0].expected_version.map_or(7, |v| v + 7));
                }
                Some(Fault::FloatData) => writes[0].data = Some(float),
            }
            writes
        })
}

/// One step: a block drawn from the seed, or a table creation.
#[derive(Debug, Clone)]
pub enum Step {
    Block(u64),
    CreateTable(usize),
}

pub fn arb_step() -> impl Strategy<Value = Step> {
    prop_oneof![
        4 => any::<u64>().prop_map(Step::Block),
        1 => (0..TABLES.len()).prop_map(Step::CreateTable),
    ]
}
