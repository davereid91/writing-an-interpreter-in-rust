use lazy_static::lazy_static;
use std::{collections::HashMap, rc::Rc};

use crate::{
    evaluator::EvalError,
    object::{BuiltInFunction, Object},
};

lazy_static! {
    pub static ref BUILTINS: HashMap<&'static str, BuiltInFunction> =
        HashMap::from([("len", len as BuiltInFunction)]);
}

fn len(args: Vec<Rc<Object>>) -> Result<Rc<Object>, EvalError> {
    if args.len() != 1 {
        return Err(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &*args[0] {
        Object::String(str) => Ok(Rc::new(Object::Integer(str.len() as i64))),
        _ => Err(format!(
            "argument to `len` not supported, got {}",
            &*args[0].get_type()
        )),
    }
}
