// Custom made CPU "Sharp LR35902" aka "SM83"

// F-Register positions
const ZERO_FLAG_BYTE_POSITION: u8 = 7;
const SUBTRACT_FLAG_BYTE_POSITION: u8 = 6;
const HALF_CARRY_FLAG_BYTE_POSITION: u8 = 5;
const CARRY_FLAG_BYTE_POSITION: u8 = 4;

// CPU
pub struct CPU {
    registers: Registers,   // A,B,C,D,E,F,H,L
    pc: u16,                // program counter
    sp: u16,                // stack pointer
    bus: MemoryBus,         // memory goes through here
}

// 8-bit registers
pub struct Registers {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: u8,
    h: u8,
    l: u8,
}

// flags register (lower 8 bits of AF => z, n, h, c)
struct FlagsRegister {
    zero: bool,       // Bit 7, z
    subtract: bool,   // Bit 6, n
    half_carry: bool, // Bit 5, h
    carry: bool,      // Bit 4, c
}

// combine and split registers
impl Registers {
    fn get_af(&self) -> u16{
        (self.a as u16) << 8 | self.f as u16
    }

    fn split_af(&mut self, value: u16) {
        self.a = ((value & 0xFF00) >> 8) as u8;
        self.f = (value & 0xF0) as u8; // flag, lower 4 bits are always '0', used 0x0F0
    }

    fn get_bc(&self) -> u16 {
        (self.b as u16) << 8 | self.c as u16
    }

    fn split_bc(&mut self, value: u16) {
        self.b = ((value & 0xFF00) >> 8) as u8;
        self.c = (value & 0x00FF) as u8;
    }

    fn get_de(&self) -> u16 {
        (self.d as u16) << 8 | self.e as u16
    }

    fn split_de(&mut self, value: u16) {
        self.d = ((value & 0xFF00) >> 8) as u8;
        self.e = (value & 0x00FF) as u8;
    }

    fn get_hl(&self) -> u16 {
        (self.h as u16) << 8 | self.l as u16
    }

    fn split_hl(&mut self, value: u16) {
        self.h = ((value & 0xFF00) >> 8) as u8;
        self.l = (value & 0x00FF) as u8;
    }
}

// Convert register into 8-Bit number and back

// struct -> byte
impl std::convert::From<FlagsRegister> for u8 {
    fn from(flag: FlagsRegister) -> u8 {
        (if flag.zero { 1 } else { 0 } << ZERO_FLAG_BYTE_POSITION)
            | (if flag.subtract { 1 } else { 0 } << SUBTRACT_FLAG_BYTE_POSITION)
            | (if flag.half_carry { 1 } else { 0 } << HALF_CARRY_FLAG_BYTE_POSITION)
            | (if flag.carry { 1 } else { 0 } << CARRY_FLAG_BYTE_POSITION)
    }
}

// byte -> struct
impl std::convert::From<u8> for FlagsRegister {
    fn from(byte: u8) -> Self {
        let zero = ((byte >> ZERO_FLAG_BYTE_POSITION) & 0b1) != 0;
        let subtract = ((byte >> SUBTRACT_FLAG_BYTE_POSITION) & 0b1) != 0;
        let half_carry = ((byte >> HALF_CARRY_FLAG_BYTE_POSITION) & 0b1) != 0;
        let carry = ((byte >> CARRY_FLAG_BYTE_POSITION) & 0b1) != 0;

        FlagsRegister {
            zero,
            subtract,
            half_carry,
            carry,
        }
    }
}

// CPU SM83 instruction set

enum Instruction {
    ADD(ArithmeticTarget), // ADD A, r8
    SUB(ArithmeticTarget), // SUB A, r8
}

enum ArithmeticTarget {
    A, B, C, D, E, H, L
}

impl CPU {
    fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::ADD(target) => match target {
                ArithmeticTarget::A => {
                    let value = self.registers.a;
                    let new_value = self.add(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::B => {
                    let value = self.registers.b;
                    let new_value = self.add(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::C => {
                    let value = self.registers.c;
                    let new_value = self.add(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::D => {
                    let value = self.registers.d;
                    let new_value = self.add(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::E => {
                    let value = self.registers.e;
                    let new_value = self.add(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::H => {
                    let value = self.registers.h;
                    let new_value = self.add(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::L => {
                    let value = self.registers.l;
                    let new_value = self.add(value);
                    self.registers.a = new_value;
                }
            },

            Instruction::SUB(target) => match target {
                ArithmeticTarget::A => {
                    let value = self.registers.a;
                    let new_value = self.subtract(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::B => {
                    let value = self.registers.b;
                    let new_value = self.subtract(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::C => {
                    let value = self.registers.c;
                    let new_value = self.subtract(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::D => {
                    let value = self.registers.d;
                    let new_value = self.subtract(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::E => {
                    let value = self.registers.e;
                    let new_value = self.subtract(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::H => {
                    let value = self.registers.h;
                    let new_value = self.subtract(value);
                    self.registers.a = new_value;
                }

                ArithmeticTarget::L => {
                    let value = self.registers.l;
                    let new_value = self.subtract(value);
                    self.registers.a = new_value;
                }
            },
        }
    }

    fn add(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_add(value);
        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = did_overflow;
        self.registers.f.half_carry = (self.registers.a & 0xF) + (value & 0xF) > 0xF;
        new_value
    }

    fn subtract(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_sub(value);
        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = true;
        self.registers.f.carry = did_overflow;
        self.registers.f.half_carry = (self.registers.a & 0xF) < (value & 0xF);
        new_value
    }
}
