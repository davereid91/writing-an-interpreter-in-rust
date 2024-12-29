use std::collections::HashMap;
use std::fmt::Display;

use byteorder::{BigEndian, ByteOrder};
use lazy_static::lazy_static;

lazy_static! {
    pub static ref Definitions: HashMap<Opcode, Definition<'static>> = HashMap::from([
        (
            Opcode::OpConstant,
            Definition {
                name: "OpConstant",
                operand_width: &[2]
            }
        ),
        (
            Opcode::OpAdd,
            Definition {
                name: "OpAdd",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpSub,
            Definition {
                name: "OpSub",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpMul,
            Definition {
                name: "OpMul",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpDiv,
            Definition {
                name: "OpDiv",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpPop,
            Definition {
                name: "OpPop",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpTrue,
            Definition {
                name: "OpTrue",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpFalse,
            Definition {
                name: "OpFalse",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpEqual,
            Definition {
                name: "opequal",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpNotEqual,
            Definition {
                name: "OpNotEqual",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpGreaterThan,
            Definition {
                name: "OpGreaterThan",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpMinus,
            Definition {
                name: "OpMinus",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpBang,
            Definition {
                name: "OpBang",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpJumpNotTruthy,
            Definition {
                name: "OpJumpNotTruthy",
                operand_width: &[2]
            }
        ),
        (
            Opcode::OpJump,
            Definition {
                name: "OpJump",
                operand_width: &[2]
            }
        ),
        (
            Opcode::OpNull,
            Definition {
                name: "OpNull",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpGetGlobal,
            Definition {
                name: "OpGetGlobal",
                operand_width: &[2]
            }
        ),
        (
            Opcode::OpSetGlobal,
            Definition {
                name: "OpSetGlobal",
                operand_width: &[2]
            }
        ),
        (
            Opcode::OpArray,
            Definition {
                name: "OpArray",
                operand_width: &[2]
            }
        ),
        (
            Opcode::OpHash,
            Definition {
                name: "OpHash",
                operand_width: &[2]
            }
        ),
        (
            Opcode::OpIndex,
            Definition {
                name: "OpIndex",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpCall,
            Definition {
                name: "OpCall",
                operand_width: &[1]
            }
        ),
        (
            Opcode::OpReturnValue,
            Definition {
                name: "OpReturnValue",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpReturn,
            Definition {
                name: "OpReturn",
                operand_width: &[]
            }
        ),
        (
            Opcode::OpGetLocal,
            Definition {
                name: "OpGetLocal",
                operand_width: &[1]
            }
        ),
        (
            Opcode::OpSetLocal,
            Definition {
                name: "OpSetLocal",
                operand_width: &[1]
            }
        ),
        (
            Opcode::OpGetBuiltIn,
            Definition {
                name: "OpGetBuiltIn",
                operand_width: &[1]
            }
        ),
        (
            Opcode::OpClosure,
            Definition {
                name: "OpClosure",
                operand_width: &[2, 1]
            }
        ),
        (
            Opcode::OpGetFree,
            Definition {
                name: "OpGetFree",
                operand_width: &[1]
            }
        ),
        (
            Opcode::OpCurrentClosure,
            Definition {
                name: "OpCurrentClosure",
                operand_width: &[]
            }
        ),
    ]);
}

pub type Instructions = Vec<u8>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Opcode {
    OpConstant,
    OpAdd,
    OpSub,
    OpMul,
    OpDiv,
    OpPop,
    OpTrue,
    OpFalse,
    OpEqual,
    OpNotEqual,
    OpGreaterThan,
    OpMinus,
    OpBang,
    OpJumpNotTruthy,
    OpJump,
    OpNull,
    OpGetGlobal,
    OpSetGlobal,
    OpArray,
    OpHash,
    OpIndex,
    OpCall,
    OpReturnValue,
    OpReturn,
    OpGetLocal,
    OpSetLocal,
    OpGetBuiltIn,
    OpClosure,
    OpGetFree,
    OpCurrentClosure
}

pub struct Definition<'a> {
    pub name: &'a str,
    pub operand_width: &'a [u8],
}

impl Display for Opcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Opcode::OpConstant => write!(f, "OpConstant"),
            Opcode::OpAdd => write!(f, "OpAdd"),
            Opcode::OpSub => write!(f, "OpSub"),
            Opcode::OpMul => write!(f, "OpMul"),
            Opcode::OpDiv => write!(f, "OpDiv"),
            Opcode::OpPop => write!(f, "OpPop"),
            Opcode::OpTrue => write!(f, "OpTrue"),
            Opcode::OpFalse => write!(f, "OpFalse"),
            Opcode::OpEqual => write!(f, "OpEqual"),
            Opcode::OpNotEqual => write!(f, "OpNotEqual"),
            Opcode::OpGreaterThan => write!(f, "OpGreaterThan"),
            Opcode::OpMinus => write!(f, "OpMinus"),
            Opcode::OpBang => write!(f, "OpBang"),
            Opcode::OpJumpNotTruthy => write!(f, "OpJumpNotTruthy"),
            Opcode::OpJump => write!(f, "OpJump"),
            Opcode::OpNull => write!(f, "OpNull"),
            Opcode::OpGetGlobal => write!(f, "OpGetGlobal"),
            Opcode::OpSetGlobal => write!(f, "OpSetGLobal"),
            Opcode::OpArray => write!(f, "OpArray"),
            Opcode::OpHash => write!(f, "OpHash"),
            Opcode::OpIndex => write!(f, "OpIndex"),
            Opcode::OpCall => write!(f, "OpCall"),
            Opcode::OpReturnValue => write!(f, "OpReturnValue"),
            Opcode::OpReturn => write!(f, "OpReturn"),
            Opcode::OpGetLocal => write!(f, "OpGetLocal"),
            Opcode::OpSetLocal => write!(f, "OpSetLocal"),
            Opcode::OpGetBuiltIn => write!(f, "OpGetBuiltIn"),
            Opcode::OpClosure => write!(f, "OpClosure"),
            Opcode::OpGetFree => write!(f, "OpGetFree"),
            Opcode::OpCurrentClosure => write!(f, "OpCurrentClosure"),
        }
    }
}

impl TryFrom<u8> for Opcode {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::OpConstant),
            1 => Ok(Self::OpAdd),
            2 => Ok(Self::OpSub),
            3 => Ok(Self::OpMul),
            4 => Ok(Self::OpDiv),
            5 => Ok(Self::OpPop),
            6 => Ok(Self::OpTrue),
            7 => Ok(Self::OpFalse),
            8 => Ok(Self::OpEqual),
            9 => Ok(Self::OpNotEqual),
            10 => Ok(Self::OpGreaterThan),
            11 => Ok(Self::OpMinus),
            12 => Ok(Self::OpBang),
            13 => Ok(Self::OpJumpNotTruthy),
            14 => Ok(Self::OpJump),
            15 => Ok(Self::OpNull),
            16 => Ok(Self::OpGetGlobal),
            17 => Ok(Self::OpSetGlobal),
            18 => Ok(Self::OpArray),
            19 => Ok(Self::OpHash),
            20 => Ok(Self::OpIndex),
            21 => Ok(Self::OpCall),
            22 => Ok(Self::OpReturnValue),
            23 => Ok(Self::OpReturn),
            24 => Ok(Self::OpGetLocal),
            25 => Ok(Self::OpSetLocal),
            26 => Ok(Self::OpGetBuiltIn),
            27 => Ok(Self::OpClosure),
            28 => Ok(Self::OpGetFree),
            29 => Ok(Self::OpCurrentClosure),
            _ => Err("Conversion of Opcode from u8 failed"),
        }
    }
}

pub fn make(op: Opcode, operands: &[usize]) -> Instructions {
    let definition = Definitions.get(&op);

    match definition {
        Some(def) => {
            let widths = def.operand_width;
            let mut instruction = vec![op as u8];

            for (o, w) in operands.iter().zip(widths) {
                match w {
                    1 => {
                        instruction.push(*o as u8);
                    }

                    2 => {
                        let bytes = (*o as u16).to_be_bytes();

                        instruction.extend_from_slice(&bytes);
                    }
                    _ => panic!("Unknown operand"),
                }
            }

            return instruction;
        }
        None => vec![],
    }
}

pub fn pretty_print_instructions(instructions: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;

    while i < instructions.len() {
        let opcode: Opcode = instructions[i].try_into().unwrap();
        let definition = Definitions.get(&opcode);

        match definition {
            Some(def) => {
                let (operands, read) = read_operands(def, &instructions[i + 1..]);
                out += format!(
                    "{:0width$} {}\n",
                    i,
                    format_instructions(def, &operands),
                    width = 4
                )
                .as_str();
                i += 1 + read;
            }
            None => {
                out += format!("ERROR: Definition not found").as_str();
                continue;
            }
        }
    }

    out
}

pub fn format_instructions(def: &Definition, operands: &[usize]) -> String {
    let operand_count = def.operand_width.len();

    if operand_count != operands.len() {
        return format!(
            "ERROR: Operand len {} does not match defined {}\n",
            operands.len(),
            operand_count
        );
    }

    match operand_count {
        0 => def.name.to_string(),
        1 => format!("{} {}", def.name, operands[0]),
        2 => format!("{} {} {}", def.name, operands[0], operands[1]),
        _ => format!("ERROR: unhandled operand count for {}\n", def.name),
    }
}

pub fn read_operands(def: &Definition, instructions: &[u8]) -> (Vec<usize>, usize) {
    let mut operands: Vec<usize> = vec![0; def.operand_width.len()];
    let mut offset = 0;

    for (i, width) in def.operand_width.iter().enumerate() {
        match width {
            1 => {
                operands[i] = read_uint_8(&instructions[offset..]) as usize;
            }
            2 => {
                operands[i] = read_uint_16(&instructions[offset..]) as usize;
            }
            _ => panic!("Unknown width"),
        }

        offset += *width as usize;
    }

    (operands, offset)
}

pub fn read_uint_8(instructions: &[u8]) -> u8 {
    instructions[0] as u8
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
            operands: &'a [usize],
            expected: &'a [u8],
        }

        let tests = [
            Test {
                op: Opcode::OpConstant,
                operands: &[65534],
                expected: &[Opcode::OpConstant as u8, 255, 254],
            },
            Test {
                op: Opcode::OpAdd,
                operands: &[],
                expected: &[Opcode::OpAdd as u8],
            },
            Test {
                op: Opcode::OpGetLocal,
                operands: &[255],
                expected: &[Opcode::OpGetLocal as u8, 255],
            },
            Test {
                op: Opcode::OpClosure,
                operands: &[65534, 255],
                expected: &[Opcode::OpClosure as u8, 255, 254, 255],
            },
        ];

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
            make(Opcode::OpAdd, &[]),
            make(Opcode::OpGetLocal, &[1]),
            make(Opcode::OpConstant, &[2]),
            make(Opcode::OpConstant, &[65535]),
            make(Opcode::OpClosure, &[65535, 255]),
        ]
        .concat();
        let expected = "0000 OpAdd\n0001 OpGetLocal 1\n0003 OpConstant 2\n0006 OpConstant 65535\n0009 OpClosure 65535 255\n";

        assert_eq!(pretty_print_instructions(&instructions), expected);
    }

    #[test]
    fn test_read_operands() {
        struct Test<'a> {
            op: Opcode,
            operands: &'a [usize],
            bytes_read: usize,
        }

        let tests = [
            Test {
                op: Opcode::OpConstant,
                operands: &[65535],
                bytes_read: 2,
            },
            Test {
                op: Opcode::OpGetLocal,
                operands: &[255],
                bytes_read: 1,
            },
            Test {
                op: Opcode::OpClosure,
                operands: &[65535, 255],
                bytes_read: 3,
            },
        ];

        for test in tests {
            let instruction = make(test.op, test.operands);
            let definition = Definitions.get(&test.op);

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
        }
    }
}
