use std::fmt::Display;

// type ObjectType = String;
//
// trait Object {
//     fn object_type(&self) -> ObjectType;
//     fn inspect(&self) -> String;
// }

pub enum ObjectEnum {
    Integer(i64),
    Boolean(bool),
    Null
}

impl Display for ObjectEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ObjectEnum::Integer(int) => write!(f, "{int}"),
            ObjectEnum::Boolean(boolean) => write!(f, "{boolean}"),
            ObjectEnum::Null => write!(f, "null")
        }
    }
}


