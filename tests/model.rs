// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The models' invariants, over made-up data: no authority's.

use training_shared_kernel::model::{CompetencyModel, Group, Item, ItemId, ModelError, SourceId};

fn item(id: &str, items: Vec<Item>) -> Item {
    Item {
        id: ItemId::new(id),
        label: id.to_uppercase(),
        text: format!("Text of {id}."),
        items,
    }
}

fn group(id: &str, groups: Vec<Group>, criteria: Vec<Item>) -> Group {
    Group {
        id: ItemId::new(id),
        label: id.to_uppercase(),
        title: format!("Title of {id}"),
        description: vec![],
        groups,
        criteria,
        conditions: vec![],
        knowledge: vec![],
    }
}

/// An outer group `g1` holding `g1.1`, whose criteria are `a` and `b`, with
/// `b` listing `b-i` and `b-ii`; `g1` has a condition and some knowledge.
fn groups() -> Vec<Group> {
    let mut outer = group(
        "g1",
        vec![group(
            "g1.1",
            vec![],
            vec![
                item("a", vec![]),
                item("b", vec![item("b-i", vec![]), item("b-ii", vec![])]),
            ],
        )],
        vec![],
    );
    outer.conditions = vec![item("cond", vec![])];
    outer.knowledge = vec![item("know", vec![])];
    vec![outer]
}

fn levels(n: usize) -> Vec<String> {
    ["Outer", "Inner", "Innermost"][..n]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn model() -> CompetencyModel {
    CompetencyModel::new(SourceId::new("standards-1"), levels(2), groups()).unwrap()
}

#[test]
fn a_model_finds_its_groups_with_their_levels() {
    let model = model();
    let (outer, level) = model.group(&ItemId::new("g1")).unwrap();
    assert_eq!((outer.label.as_str(), level), ("G1", "Outer"));
    let (inner, level) = model.group(&ItemId::new("g1.1")).unwrap();
    assert_eq!((inner.title.as_str(), level), ("Title of g1.1", "Inner"));
    assert!(model.group(&ItemId::new("a")).is_none());
}

#[test]
fn a_model_grades_criteria_without_sub_items_and_sub_items() {
    let model = model();
    for graded in ["a", "b-i", "b-ii"] {
        assert!(model.is_graded(&ItemId::new(graded)), "{graded}");
    }
    // A criterion that lists sub-items is not graded itself, nor are a
    // group's conditions and knowledge, nor a group.
    for not_graded in ["b", "cond", "know", "g1.1", "unknown"] {
        assert!(!model.is_graded(&ItemId::new(not_graded)), "{not_graded}");
    }
    assert_eq!(
        model.criterion(&ItemId::new("b")).map(|i| i.items.len()),
        Some(2)
    );
    assert!(model.criterion(&ItemId::new("cond")).is_none());
}

#[test]
fn a_model_refuses_an_id_given_twice() {
    let mut twice = groups();
    twice[0].knowledge.push(item("b-ii", vec![]));
    assert_eq!(
        CompetencyModel::new(SourceId::new("s"), levels(2), twice),
        Err(ModelError::DuplicateItem(ItemId::new("b-ii")))
    );

    let mut group_and_item = groups();
    group_and_item[0].groups[0]
        .criteria
        .push(item("g1", vec![]));
    assert_eq!(
        CompetencyModel::new(SourceId::new("s"), levels(2), group_and_item),
        Err(ModelError::DuplicateItem(ItemId::new("g1")))
    );
}

#[test]
fn a_model_refuses_a_group_nested_deeper_than_its_levels() {
    assert_eq!(
        CompetencyModel::new(SourceId::new("s"), levels(1), groups()),
        Err(ModelError::UnnamedLevel(ItemId::new("g1.1")))
    );
    assert!(CompetencyModel::new(SourceId::new("s"), levels(3), groups()).is_ok());
}
