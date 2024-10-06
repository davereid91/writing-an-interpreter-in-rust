use std::collections::HashMap;

use lazy_static::lazy_static;

lazy_static! {
    pub static ref Definitions: HashMap<Opcode, Definition<'static>> = HashMap::from([(
        Opcode::OpConstant,
        Definition {
            name: "OpConstant",
            operand_width: &[2]
        }
    )]);
}

pub type Instructions = Vec<u8>;
// type Opcode = u8;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Opcode {
    OpConstant,
}

pub struct Definition<'a> {
    pub name: &'a str,
    pub operand_width: &'a [u8],
}

pub fn make(op: Opcode, operands: &[u16]) -> Vec<u8> {
    let definition = Definitions.get(&op);

    match definition {
        Some(def) => {
            let widths = def.operand_width;

            for (o, w) in operands.iter().zip(widths) {
                match w {
                    2 => {
                        let bytes = o.to_be_bytes();

                        return vec![op as u8, bytes[0], bytes[1]];
                    }
                    _ => panic!("Unknown operand"),
                }
            }

            return vec![];
        }
        None => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make() {
        struct Test<'a> {
            op: Opcode,
            operands: &'a [u16],
            expected: &'a [u8],
        }

        let tests = [Test {
            op: Opcode::OpConstant,
            operands: &[65534],
            expected: &[Opcode::OpConstant as u8, 255, 254],
        }];

        for test in tests {
            let instruction = make(test.op, test.operands);

            assert_eq!(instruction.len(), test.expected.len());

            for (i, b) in test.expected.iter().enumerate() {
                assert_eq!(instruction[i], test.expected[i]);
            }
        }
    }
}
