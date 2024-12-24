use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
pub enum Scope {
    Global,
    Local,
    BuiltIn,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Symbol {
    name: String,
    pub scope: Scope,
    pub index: usize,
}

pub struct SymbolTable {
    pub outer: Option<Rc<RefCell<SymbolTable>>>,
    store: HashMap<String, Rc<Symbol>>,
    pub num_definitions: usize,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self {
            outer: None,
            store: HashMap::new(),
            num_definitions: 0,
        }
    }

    pub fn new_enclosed(outer: Rc<RefCell<SymbolTable>>) -> Self {
        let mut s = Self::new();
        s.outer = Some(outer);
        s
    }

    pub fn define(&mut self, name: &str) -> &Symbol {
        let symbol = Symbol {
            name: name.to_string(),
            index: self.num_definitions,
            scope: if self.outer.is_none() {
                Scope::Global
            } else {
                Scope::Local
            },
        };
        self.store.insert(name.to_string(), Rc::new(symbol));
        self.num_definitions += 1;

        &self.store[name]
    }

    pub fn resolve(&self, name: &str) -> Option<Rc<Symbol>> {
        self.store.get(name).cloned().or_else(|| {
            self.outer
                .as_ref()
                .and_then(|outer| outer.borrow().resolve(name))
        })
    }

    pub fn define_builtin(&mut self, index: usize, name: String) {
        let symbol = Symbol {
            name: name.clone(),
            index,
            scope: Scope::BuiltIn,
        };

        self.store.insert(name, Rc::new(symbol));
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
            (
                "c".to_string(),
                Symbol {
                    name: "c".to_string(),
                    scope: Scope::Local,
                    index: 0,
                },
            ),
            (
                "d".to_string(),
                Symbol {
                    name: "d".to_string(),
                    scope: Scope::Local,
                    index: 1,
                },
            ),
            (
                "e".to_string(),
                Symbol {
                    name: "e".to_string(),
                    scope: Scope::Local,
                    index: 0,
                },
            ),
            (
                "f".to_string(),
                Symbol {
                    name: "f".to_string(),
                    scope: Scope::Local,
                    index: 1,
                },
            ),
        ]);

        let mut global = SymbolTable::new();

        let a = global.define("a");
        assert_eq!(a, &expected["a"]);

        let b = global.define("b");
        assert_eq!(b, &expected["b"]);

        let mut first_local = SymbolTable::new_enclosed(Rc::new(RefCell::new(global)));

        let c = first_local.define("c");
        assert_eq!(c, &expected["c"]);

        let d = first_local.define("d");
        assert_eq!(d, &expected["d"]);

        let mut second_local = SymbolTable::new_enclosed(Rc::new(RefCell::new(first_local)));

        let e = second_local.define("e");
        assert_eq!(e, &expected["e"]);

        let f = second_local.define("f");
        assert_eq!(f, &expected["f"]);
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
                        &*result, &*sym,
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

        let mut local = SymbolTable::new_enclosed(Rc::new(RefCell::new(global)));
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
                        &*result, &*sym,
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
        let global = Rc::new(RefCell::new(SymbolTable::new()));
        global.borrow_mut().define("a");
        global.borrow_mut().define("b");

        let first_local = Rc::new(RefCell::new(SymbolTable::new_enclosed(global.clone())));
        first_local.borrow_mut().define("c");
        first_local.borrow_mut().define("d");

        let second_local = Rc::new(RefCell::new(SymbolTable::new_enclosed(first_local.clone())));
        second_local.borrow_mut().define("e");
        second_local.borrow_mut().define("f");

        let tests = [
            (
                first_local,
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
                second_local,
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
            for symbol in &expected_symbols {
                let table = table.borrow();
                let result = table.resolve(&symbol.name);

                match result {
                    Some(result) => {
                        assert_eq!(
                            &*result, &*symbol,
                            "expected {} to resolve to {:?}, got {:?}",
                            symbol.name, symbol, result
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

    #[test]
    fn test_define_resolve_builtins() {
        let global = Rc::new(RefCell::new(SymbolTable::new()));

        let first_local = Rc::new(RefCell::new(SymbolTable::new_enclosed(global.clone())));
        let second_local = Rc::new(RefCell::new(SymbolTable::new_enclosed(first_local.clone())));

        let tests = [
            Symbol {
                name: "a".to_string(),
                scope: Scope::BuiltIn,
                index: 0,
            },
            Symbol {
                name: "b".to_string(),
                scope: Scope::BuiltIn,
                index: 1,
            },
            Symbol {
                name: "c".to_string(),
                scope: Scope::BuiltIn,
                index: 2,
            },
            Symbol {
                name: "d".to_string(),
                scope: Scope::BuiltIn,
                index: 3,
            },
        ];

        for (i, v) in tests.iter().enumerate() {
            global.borrow_mut().define_builtin(i, v.name.to_string());
        }

        for table in &[global, first_local, second_local] {
            for symbol in &tests {
                match table.borrow().resolve(&symbol.name) {
                    Some(result) => assert_eq!(
                        result.as_ref(),
                        symbol,
                        "expected {} to resolve to {:?}, got={:?}",
                        symbol.name,
                        symbol,
                        result.as_ref()
                    ),
                    None => panic!("name {} not resolvable", symbol.name),
                }
            }
        }
    }
}
