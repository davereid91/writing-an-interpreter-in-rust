use std::{collections::HashMap, fmt::Display};

use byteorder::{BigEndian, ByteOrder};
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

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Opcode {
    OpConstant,
}

pub struct Definition<'a> {
    pub name: &'a str,
    pub operand_width: &'a [u8],
}

pub fn make(op: Opcode, operands: &[u16]) -> Instructions {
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

pub fn pretty_print_instructions(instructions: &[u8]) -> String {
    return "".to_string();
}

pub fn read_operands(def: &Definition, instructions: &[u8]) -> (Vec<u16>, usize) {
    let mut operands = vec![0; def.operand_width.len()];
    let mut offset = 0;

    for (i, width) in def.operand_width.iter().enumerate() {
        match width {
            2 => {
                operands[i] = read_uint_16(&instructions[offset..]);
            }
            _ => panic!("Unknown width"),
        }

        offset += *width as usize;
    }

    (operands, offset)
}

pub fn read_uint_16(instructions: &[u8]) -> u16 {
    BigEndian::read_u16(instructions)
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

            for (i, _) in test.expected.iter().enumerate() {
                assert_eq!(instruction[i], test.expected[i]);
            }
        }
    }

    #[test]
    fn test_instruction_string() {
        let instructions = vec![
            make(Opcode::OpConstant, &[1]),
            make(Opcode::OpConstant, &[2]),
            make(Opcode::OpConstant, &[65535]),
        ]
        .concat();
        let expected = "0000 OpConstant 1
        0003 OpConstant 2
        0006 OpConstant 65535";

        assert_eq!(pretty_print_instructions(&instructions), expected);
    }

    #[test]
    fn test_read_operands() {
        struct Test<'a> {
            op: Opcode,
            operands: &'a [u16],
            bytes_read: usize,
        }

        let tests = [Test {
            op: Opcode::OpConstant,
            operands: &[65535],
            bytes_read: 2,
        }];

        for test in tests {
            let instruction = make(test.op, test.operands);
            let definition = Definitions.get(&Opcode::OpConstant);

            match definition {
                Some(def) => {
                    let (operands_read, n) = read_operands(&def, &instruction[1..]);

                    assert_eq!(test.bytes_read, n.into());

                    for (i, want) in test.operands.iter().enumerate() {
                        assert_eq!(operands_read[i], *want);
                    }
                }
                None => panic!("Definition not found"),
            }

            // assert_eq!(instruction.len(), test.expected.len());
            //
            // for (i, _) in test.expected.iter().enumerate() {
            //     assert_eq!(instruction[i], test.expected[i]);
            // }
        }
    }
}
