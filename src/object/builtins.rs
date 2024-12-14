use lazy_static::lazy_static;
use std::{collections::HashMap, rc::Rc};

use super::{BuiltInFunction, Object};

type BuiltInErr = String;

lazy_static! {
    pub static ref BUILTINS: HashMap<&'static str, (BuiltInFunction, usize)> = HashMap::from([
        ("len", (len as BuiltInFunction, 0)),
        ("puts", (puts as BuiltInFunction, 1)),
        ("first", (first as BuiltInFunction, 2)),
        ("last", (last as BuiltInFunction, 3)),
        ("rest", (rest as BuiltInFunction, 4)),
        ("push", (push as BuiltInFunction, 5)),
    ]);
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
