use std::{cell::RefCell, collections::HashMap, fmt::Display, rc::Rc};

use crate::{
    ast::{BlockStatement, Identifier},
    evaluator::EvalError,
};

pub type BuiltInFunction = fn(args: Vec<Rc<Object>>) -> Result<Rc<Object>, EvalError>;

pub enum Object {
    Integer(i64),
    Boolean(bool),
    Return(Rc<Object>),
    Fn(Fn),
    String(String),
    BuiltIn(BuiltInFunction),
    Array(Vec<Rc<Object>>),
    Null,
}

pub struct Fn {
    pub parameters: Vec<Identifier>,
    pub body: BlockStatement,
    pub env: Env,
}

pub type Env = Rc<RefCell<Environment>>;

pub struct Environment {
    store: HashMap<String, Rc<Object>>,
    outer: Option<Env>,
}

impl Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Object::Integer(i) => write!(f, "{i}"),
            Object::Boolean(bool) => write!(f, "{bool}"),
            Object::Return(rtn) => write!(f, "{rtn}"),
            Object::Null => write!(f, "null"),
            Object::Fn(fnc) => {
                let params = fnc
                    .parameters
                    .iter()
                    .map(|param| param.value.clone())
                    .collect::<Vec<String>>()
                    .join(", ");

                write!(f, "fn({params}) {{\n {} \n}}", fnc.body)
            }
            Object::String(string) => write!(f, "{string}"),
            Object::BuiltIn(_) => write!(f, "builtin function"),
            Object::Array(arr) => {
                let elements = arr
                    .iter()
                    .map(|el| el.to_string())
                    .collect::<Vec<String>>()
                    .join(", ");

                write!(f, "[{}]", elements)
            }
        }
    }
}

impl Object {
    pub fn get_type(&self) -> &str {
        match self {
            Object::Integer(_) => "INTEGER",
            Object::Boolean(_) => "BOOLEAN",
            Object::Return(_) => "RETURN",
            Object::Fn(_) => "FUNCTION",
            Object::String(_) => "STRING",
            Object::BuiltIn(_) => "BUILTIN",
            Object::Array(_) => "ARRAY",
            Object::Null => "NULL",
        }
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

impl Environment {
    pub fn new() -> Self {
        Self {
            store: HashMap::new(),
            outer: None,
        }
    }

    pub fn new_enclosed_environment(outer: Env) -> Self {
        let mut env = Self::new();
        env.outer = Some(outer);

        env
    }

    pub fn get(&self, name: &str) -> Option<Rc<Object>> {
        self.store.get(name).cloned().or_else(|| {
            self.outer
                .as_ref()
                .and_then(|outer| outer.borrow().get(name))
        })
    }

    pub fn set(&mut self, name: String, val: Rc<Object>) -> Rc<Object> {
        let obj = Rc::clone(&val);

        self.store.insert(name, val);

        obj
    }
}
