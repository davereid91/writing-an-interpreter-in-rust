use std::collections::HashMap;

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum Scope {
    Global,
    Local,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Symbol {
    name: String,
    scope: Scope,
    pub index: usize,
}

pub struct SymbolTable {
    store: HashMap<String, Symbol>,
    num_definitions: usize,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self {
            store: HashMap::new(),
            num_definitions: 0,
        }
    }

    pub fn new_enclosed() -> Self {
        todo!();
    }

    pub fn define(&mut self, name: &str) -> &Symbol {
        let symbol = Symbol {
            name: name.to_string(),
            index: self.num_definitions,
            scope: Scope::Global,
        };
        self.store.insert(name.to_string(), symbol);
        self.num_definitions += 1;

        &self.store[name]
    }

    pub fn resolve(&mut self, name: &str) -> Option<&Symbol> {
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
        assert_eq!(a, &expected["a"]);

        let b = global.define("b");
        assert_eq!(b, &expected["b"]);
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

    #[test]
    fn test_resolve_local() {
        let mut global = SymbolTable::new();
        global.define("a");
        global.define("b");

        let mut local = SymbolTable::new_enclosed();
        local.define("c");
        local.define("d");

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
            Symbol {
                name: "c".to_string(),
                scope: Scope::Local,
                index: 0,
            },
            Symbol {
                name: "d".to_string(),
                scope: Scope::Local,
                index: 1,
            },
        ];

        for sym in &expected {
            let result = local.resolve(&sym.name);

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

    #[test]
    fn test_resolve_nested_local() {
        let mut global = SymbolTable::new();
        global.define("a");
        global.define("b");

        let mut first_local = SymbolTable::new_enclosed();
        first_local.define("c");
        first_local.define("d");

        let mut second_local = SymbolTable::new_enclosed();
        second_local.define("e");
        second_local.define("f");

        let tests = [
            (
                &first_local,
                [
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
                    Symbol {
                        name: "c".to_string(),
                        scope: Scope::Local,
                        index: 0,
                    },
                    Symbol {
                        name: "d".to_string(),
                        scope: Scope::Local,
                        index: 1,
                    },
                ],
            ),
            (
                &second_local,
                [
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
                    Symbol {
                        name: "c".to_string(),
                        scope: Scope::Local,
                        index: 0,
                    },
                    Symbol {
                        name: "d".to_string(),
                        scope: Scope::Local,
                        index: 1,
                    },
                ],
            ),
        ];

        for (table, expected_symbols) in tests {
            for symbol in expected_symbols {
                let result = table.resolve(&symbol.name);

                match result {
                    Some(result) => {
                        assert_eq!(
                            result, symbol,
                            "expected {} to resolve to {:?}, got {:?}",
                            symbol.name, expected_symbols, result
                        );
                    }
                    None => {
                        eprintln!("name {} not resolvable", symbol.name);
                        continue;
                    }
                }
            }
        }
    }
}
