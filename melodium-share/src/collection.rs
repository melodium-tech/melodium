use crate::{Context, Data, Function, Identifier, Model, Treatment};
use melodium_common::descriptor::{
    Collection as CommonCollection, Entry, Identified, Identifier as CommonIdentifier,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::hash::Hash;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub enum Element {
    Context(Context),
    Data(Data),
    Function(Function),
    Model(Model),
    Treatment(Treatment),
}

impl Element {
    pub fn identifier(&self) -> &Identifier {
        match self {
            Element::Context(c) => &c.identifier,
            Element::Data(d) => &d.identifier,
            Element::Function(f) => &f.identifier,
            Element::Model(m) => &m.identifier,
            Element::Treatment(t) => &t.identifier,
        }
    }

    pub fn is_compiled(&self) -> bool {
        match self {
            Element::Context(_) => true,
            Element::Data(_) => true,
            Element::Function(_) => true,
            Element::Model(m) => m.implementation_kind.is_compiled(),
            Element::Treatment(t) => t.implementation_kind.is_compiled(),
        }
    }
}

impl From<&Entry> for Element {
    fn from(value: &Entry) -> Self {
        match value {
            Entry::Context(c) => Element::Context(c.as_ref().into()),
            Entry::Data(d) => Element::Data(d.as_ref().into()),
            Entry::Function(f) => Element::Function(f.as_ref().into()),
            Entry::Model(m) => Element::Model(m.into()),
            Entry::Treatment(t) => Element::Treatment(t.into()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Collection {
    elements: Vec<Element>,
}

impl Collection {
    pub fn elements(&self) -> &Vec<Element> {
        &self.elements
    }

    pub fn to_elements(self) -> Vec<Element> {
        self.elements
    }

    /// Elements the entrypoint uses, directly or not, each once and after the ones it uses itself,
    /// the entrypoint being last.
    pub fn from_entrypoint(collection: &CommonCollection, entrypoint: &CommonIdentifier) -> Self {
        let identifiers = used_first(entrypoint, |identifier| {
            collection
                .get(&identifier.into())
                .map(|element| element.uses())
                .unwrap_or_default()
        });

        Self {
            elements: identifiers
                .iter()
                .filter_map(|identifier| {
                    collection.get(&identifier.into()).map(|entry| entry.into())
                })
                .collect(),
        }
    }
}

/// `root` and everything it uses, directly or not, each once and after what it uses itself.
///
/// `uses` is called once for each, whatever the number of paths leading to it: following every
/// path takes a time and memory growing exponentially with the depth of programs.
fn used_first<T: Clone + Eq + Hash>(root: &T, uses: impl Fn(&T) -> Vec<T>) -> Vec<T> {
    let mut ordered = Vec::new();
    let mut seen = HashSet::new();
    let mut stack = vec![(root.clone(), false)];

    while let Some((element, uses_done)) = stack.pop() {
        if uses_done {
            ordered.push(element);
        } else if seen.insert(element.clone()) {
            let used = uses(&element);
            stack.push((element, true));
            stack.extend(
                used.into_iter()
                    .rev()
                    .filter(|used| !seen.contains(used))
                    .map(|used| (used, false)),
            );
        }
    }

    ordered
}

impl From<&CommonCollection> for Collection {
    fn from(collection: &CommonCollection) -> Self {
        Self {
            elements: collection
                .identifiers()
                .iter()
                .filter_map(|identifier| {
                    collection
                        .get(&(identifier.into()))
                        .map(|entry| entry.into())
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::used_first;
    use std::cell::Cell;

    #[test]
    fn elements_come_once_after_what_they_use() {
        let uses = |element: &&str| match *element {
            "main" => vec!["a", "b", "a"],
            "a" => vec!["c"],
            "b" => vec!["a", "d"],
            "d" => vec!["c"],
            _ => vec![],
        };
        assert_eq!(used_first(&"main", uses), ["c", "a", "d", "b", "main"]);
    }

    #[test]
    fn elements_are_followed_once_whatever_the_paths_to_them() {
        // 2^64 paths lead to the last one.
        let calls = Cell::new(0);
        let ordered = used_first(&0u32, |level| {
            calls.set(calls.get() + 1);
            if *level < 64 {
                vec![level + 1, level + 1]
            } else {
                vec![]
            }
        });
        assert_eq!(ordered, (0..=64).rev().collect::<Vec<_>>());
        assert_eq!(calls.get(), 65);
    }

    #[test]
    fn elements_using_each_other_end() {
        assert_eq!(used_first(&0, |element| vec![1 - element]), [1, 0]);
    }
}
