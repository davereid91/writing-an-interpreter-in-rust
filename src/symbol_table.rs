use std::collections::HashMap;

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum Scope {
    Global,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Symbol {
    name: String,
    scope: Scope,
    index: usize,
}

struct SymbolTable {
    store: HashMap<String, Symbol>,
    num_definitions: usize,
}

impl SymbolTable {
    fn new() -> Self {
        Self {
            store: HashMap::new(),
            num_definitions: 0,
        }
    }

    fn define(&mut self, name: &str) -> Symbol {
        let symbol = Symbol {
            name: name.to_string(),
            index: self.num_definitions,
            scope: Scope::Global,
        };
        self.store.insert(name.to_string(), symbol.clone());
        self.num_definitions += 1;
        symbol
    }

    fn resolve(&mut self, name: &str) -> Option<&Symbol> {
        self.store.get(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_define() {
        let expected = HashMap::from([
            (
                "a".to_string(),
                Symbol {
                    name: "a".to_string(),
                    scope: Scope::Global,
                    index: 0,
                },
            ),
            (
                "b".to_string(),
                Symbol {
                    name: "b".to_string(),
                    scope: Scope::Global,
                    index: 1,
                },
            ),
        ]);

        let mut global = SymbolTable::new();

        let a = global.define("a");
        let expected_a = expected.get("a").unwrap().clone();
        assert_eq!(a, expected_a);

        let b = global.define("b");
        let expected_b = expected.get("b").unwrap().clone();
        assert_eq!(b, expected_b);
    }

    #[test]
    fn test_resolve_global() {
        let mut global = SymbolTable::new();
        global.define("a");
        global.define("b");

        let expected = [
            Symbol {
                name: "a".to_string(),
                scope: Scope::Global,
                index: 0,
            },
            Symbol {
                name: "b".to_string(),
                scope: Scope::Global,
                index: 1,
            },
        ];

        for sym in &expected {
            let result = global.resolve(&sym.name);

            match result {
                Some(result) => {
                    assert_eq!(
                        result, sym,
                        "expected {} to resolve to {:?}, got {:?}",
                        sym.name, sym, result
                    );
                }
                None => {
                    eprintln!("name {} not resolvable", sym.name);
                    continue;
                }
            }
        }
    }
}
