pub mod builtins;

use std::{cell::RefCell, collections::HashMap, fmt::Display, hash::Hash, rc::Rc};

use crate::{
    ast::{BlockStatement, Identifier},
    code::Instructions,
    evaluator::EvalError,
};

pub type BuiltInFunction = fn(args: Vec<Rc<Object>>) -> Result<Rc<Object>, EvalError>;

#[derive(Debug)]
pub enum Object {
    Integer(i64),
    Boolean(bool),
    Return(Rc<Object>),
    Fn(Fn),
    CompiledFn(Rc<CompiledFn>),
    String(String),
    BuiltIn(BuiltInFunction),
    Array(Vec<Rc<Object>>),
    Hash(HashMap<Rc<Object>, Rc<Object>>),
    Closure(Rc<Closure>),
    Null,
}

#[derive(Debug)]
pub struct Fn {
    pub parameters: Vec<Identifier>,
    pub body: BlockStatement,
    pub env: Env,
}

#[derive(Debug)]
pub struct CompiledFn {
    pub instructions: Instructions,
    pub num_locals: usize,
    pub num_parameters: usize,
}

#[derive(Debug)]
pub struct Closure {
    pub func: Rc<CompiledFn>,
    pub free: Vec<Rc<Object>>,
}

pub type Env = Rc<RefCell<Environment>>;

#[derive(Debug)]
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
            Object::CompiledFn(fnc) => write!(f, "CompiledFunction[{:p}]", fnc),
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
            Object::Hash(hash) => {
                let elements = hash
                    .iter()
                    .map(|(key, val)| format!("{}: {}", key, val))
                    .collect::<Vec<String>>()
                    .join(", ");

                write!(f, "{{{}}}", elements)
            }
            Object::Closure(closure) => {
                write!(f, "Closure[{:p}]", closure)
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
            Object::CompiledFn(_) => "COMPILED_FUNCTION",
            Object::String(_) => "STRING",
            Object::BuiltIn(_) => "BUILTIN",
            Object::Array(_) => "ARRAY",
            Object::Hash(_) => "HASH",
            Object::Closure(_) => "CLOSURE",
            Object::Null => "NULL",
        }
    }

    pub fn is_hashable(&self) -> bool {
        match self {
            Object::Integer(_) | Object::Boolean(_) | Object::String(_) => true,
            _ => false,
        }
    }
}

impl Hash for Object {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            Object::String(str) => str.hash(state),
            Object::Boolean(bool) => bool.hash(state),
            Object::Integer(int) => int.hash(state),
            unknown => panic!("Unhashable Object. Got {}", unknown),
        }
    }
}

impl Eq for Object {}

impl PartialEq for Object {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            // Only need to compare these as these are the only key types for the Object::Hash HashMap
            (Object::Integer(i1), Object::Integer(i2)) => i1 == i2,
            (Object::Boolean(bool1), Object::Boolean(bool2)) => bool1 == bool2,
            (Object::String(str1), Object::String(str2)) => str1 == str2,
            _ => false,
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

#[cfg(test)]
mod tests {
    use std::hash::{DefaultHasher, Hash, Hasher};

    use super::Object;

    #[test]
    fn test_string_hash_key() {
        let hello1 = Object::String("Hello World".to_string());
        let hello2 = Object::String("Hello World".to_string());
        let diff1 = Object::String("My name is Johnny".to_string());
        let diff2 = Object::String("My name is Johnny".to_string());

        assert_eq!(calculate_hash(&hello1), calculate_hash(&hello2));
        assert_eq!(calculate_hash(&diff1), calculate_hash(&diff2));
        assert_ne!(calculate_hash(&hello1), calculate_hash(&diff1));
    }

    #[test]
    fn test_integer_hash_key() {
        let hello1 = Object::Integer(1);
        let hello2 = Object::Integer(1);
        let diff1 = Object::Integer(2);
        let diff2 = Object::Integer(2);

        assert_eq!(calculate_hash(&hello1), calculate_hash(&hello2));
        assert_eq!(calculate_hash(&diff1), calculate_hash(&diff2));
        assert_ne!(calculate_hash(&hello1), calculate_hash(&diff1));
    }

    #[test]
    fn test_boolean_hash_key() {
        let hello1 = Object::Boolean(true);
        let hello2 = Object::Boolean(true);
        let diff1 = Object::Boolean(false);
        let diff2 = Object::Boolean(false);

        assert_eq!(calculate_hash(&hello1), calculate_hash(&hello2));
        assert_eq!(calculate_hash(&diff1), calculate_hash(&diff2));
        assert_ne!(calculate_hash(&hello1), calculate_hash(&diff1));
    }

    fn calculate_hash<T: Hash>(t: &T) -> u64 {
        let mut s = DefaultHasher::new();
        t.hash(&mut s);
        s.finish()
    }
}
