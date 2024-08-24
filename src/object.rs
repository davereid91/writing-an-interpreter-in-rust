use std::fmt::Display;

pub enum Object {
    Integer(i64),
    Boolean(bool),
    Return(Box<Object>),
    Null,
}

impl Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Object::Integer(int) => write!(f, "{int}"),
            Object::Boolean(boolean) => write!(f, "{boolean}"),
            Object::Return(rtn) => write!(f, "{rtn}"),
            Object::Null => write!(f, "null"),
        }
    }
}
