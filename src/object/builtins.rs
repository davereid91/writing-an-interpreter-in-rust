use lazy_static::lazy_static;
use std::rc::Rc;

use super::{BuiltInFunction, Object};

type BuiltInErr = String;

lazy_static! {
    pub static ref BUILTINS: Vec<(&'static str, BuiltInFunction)> = vec![
        ("len", len as BuiltInFunction),
        ("puts", puts as BuiltInFunction),
        ("first", first as BuiltInFunction),
        ("last", last as BuiltInFunction),
        ("rest", rest as BuiltInFunction),
        ("push", push as BuiltInFunction),
    ];
}

pub fn get_builtin_by_name(name: &str) -> Option<&BuiltInFunction> {
    for def in BUILTINS.iter() {
        if def.0 == name {
            return Some(&def.1);
        }
    }

    None
}

fn len(args: Vec<Rc<Object>>) -> Result<Rc<Object>, BuiltInErr> {
    if args.len() != 1 {
        return Err(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &*args[0] {
        Object::String(str) => Ok(Rc::new(Object::Integer(str.len() as i64))),
        Object::Array(arr) => Ok(Rc::new(Object::Integer(arr.len() as i64))),
        _ => Err(format!(
            "argument to `len` not supported, got {}",
            args[0].get_type()
        )),
    }
}

fn first(args: Vec<Rc<Object>>) -> Result<Rc<Object>, BuiltInErr> {
    if args.len() != 1 {
        return Err(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &*args[0] {
        Object::Array(arr) => {
            if arr.first().is_some() {
                return Ok(Rc::clone(&arr[0]));
            }

            return Ok(Rc::new(Object::Null));
        }
        _ => Err(format!(
            "argument to `first` must be ARRAY, got {}",
            args[0].get_type()
        )),
    }
}

fn last(args: Vec<Rc<Object>>) -> Result<Rc<Object>, BuiltInErr> {
    if args.len() != 1 {
        return Err(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &*args[0] {
        Object::Array(arr) => {
            if arr.last().is_some() {
                return Ok(Rc::clone(&arr[arr.len() - 1]));
            }

            return Ok(Rc::new(Object::Null));
        }
        _ => Err(format!(
            "argument to `last` must be ARRAY, got {}",
            args[0].get_type()
        )),
    }
}

fn rest(args: Vec<Rc<Object>>) -> Result<Rc<Object>, BuiltInErr> {
    if args.len() != 1 {
        return Err(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &*args[0] {
        Object::Array(arr) => {
            if arr.len() > 0 {
                let len = arr.len() - 1;
                let mut target = vec![Rc::new(Object::Null); len];

                // I think this is going to bump the Rc::clone and won't make a brand new object.
                // It should be fine though as arrays are immutable in Monkey
                target.clone_from_slice(&arr[1..]);

                return Ok(Rc::new(Object::Array(target)));
            }

            return Ok(Rc::new(Object::Null));
        }
        _ => Err(format!(
            "argument to `rest` must be ARRAY, got {}",
            args[0].get_type()
        )),
    }
}

fn push(args: Vec<Rc<Object>>) -> Result<Rc<Object>, BuiltInErr> {
    if args.len() != 2 {
        return Err(format!(
            "wrong number of arguments. got={}, want=2",
            args.len()
        ));
    }

    match &*args[0] {
        Object::Array(arr) => {
            let mut target = vec![Rc::new(Object::Null); arr.len()];

            // I think this is going to bump the Rc::clone and won't make a brand new object.
            // It should be fine though as arrays are immutable in Monkey
            target.clone_from_slice(&arr[..]);
            target.push(Rc::clone(&args[1]));

            return Ok(Rc::new(Object::Array(target)));
        }
        _ => Err(format!(
            "argument to `push` must be ARRAY, got {}",
            args[0].get_type()
        )),
    }
}

fn puts(args: Vec<Rc<Object>>) -> Result<Rc<Object>, BuiltInErr> {
    for arg in args {
        println!("{arg}");
    }

    Ok(Rc::new(Object::Null))
}
