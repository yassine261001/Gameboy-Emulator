#![allow(dead_code)]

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

// memory bus
struct MemoryBus {
    memory: [u8; 0x10000],  // full 64KB address space
}

impl MemoryBus {
    fn read_byte(&self, address: u16) -> u8 {
        self.memory[address as usize]
    }

    fn write_byte(&mut self, address: u16, value: u8) {
        self.memory[address as usize] = value;
    }
}

// 8-bit registers
pub struct Registers {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: FlagsRegister,
    h: u8,
    l: u8,
}

// flags register (lower 8 bits of AF => z, n, h, c)
#[derive(Clone, Copy)]
struct FlagsRegister {
    zero: bool,       // Bit 7, z
    subtract: bool,   // Bit 6, n
    half_carry: bool, // Bit 5, h
    carry: bool,      // Bit 4, c
}

// combine and split registers
impl Registers {
    fn get_af(&self) -> u16{
        (self.a as u16) << 8 | u8::from(self.f) as u16
    }

    fn split_af(&mut self, value: u16) {
        self.a = ((value & 0xFF00) >> 8) as u8;
        self.f = FlagsRegister::from((value & 0xF0) as u8); // flag, lower 4 bits are always '0', used 0x0F0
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
    ADD(ArithmeticTarget), // ADD A, r8 | ADD A, [HL] | ADD A, n8
    SUB(ArithmeticTarget), // SUB A, r8 | SUB A, [HL] | SUB A, n8
    ADC(ArithmeticTarget), // ADC A, r8 | ADC A, [HL] | ADC A, n8
    SBC(ArithmeticTarget), // SBC A, r8 | SBC A, [HL] | SBC A, n8
}

enum ArithmeticTarget {
    A, B, C, D, E, H, L,
    HL, // memory at address HL
    N8, // n8: next byte after opcode
}

impl CPU {
    fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::ADD(target) => {
                let value = self.read_target(target);
                self.registers.a = self.add(value);
            },

            Instruction::SUB(target) => {
                let value = self.read_target(target);
                self.registers.a = self.sub(value);
            },

            Instruction::ADC(target) => {
                let value = self.read_target(target);
                self.registers.a = self.adc(value);
            }

            Instruction::SBC(target) => {
                let value = self.read_target(target);
                self.registers.a = self.sbc(value); 
            }
        }
    }

    // read 8-bit value an instruction works with
    fn read_target(&mut self, target: ArithmeticTarget) -> u8 {
        match target {
            ArithmeticTarget::A => self.registers.a,
            ArithmeticTarget::B => self.registers.b,
            ArithmeticTarget::C => self.registers.c,
            ArithmeticTarget::D => self.registers.d,
            ArithmeticTarget::E => self.registers.e,
            ArithmeticTarget::H => self.registers.h,
            ArithmeticTarget::L => self.registers.l,
            ArithmeticTarget::HL => self.bus.read_byte(self.registers.get_hl()),
            ArithmeticTarget::N8 => self.read_next_byte(),
        }
    }

    fn read_next_byte(&mut self) -> u8 {
        let byte = self.bus.read_byte(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }

    // ADD instruction logic
    fn add(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_add(value);
        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = did_overflow;
        self.registers.f.half_carry = (self.registers.a & 0xF) + (value & 0xF) > 0xF;
        new_value
    }

    // SUB instruction logic
    fn sub(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_sub(value);
        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = true;
        self.registers.f.carry = did_overflow;
        self.registers.f.half_carry = (self.registers.a & 0xF) < (value & 0xF);
        new_value
    }

    // ADC instruction logic
    fn adc(&mut self, value: u8) -> u8 {
        let carry = self.registers.f.carry as u8;
        let a = self.registers.a;

        let (temp, overflow1) = a.overflowing_add(value);
        let (result, overflow2) = temp.overflowing_add(carry);

        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = overflow1 || overflow2;
        self.registers.f.half_carry = (a & 0xF) + (value & 0xF) + carry > 0xF;

        result
    }

    // SBC instruction logic
    fn sbc(&mut self, value: u8) -> u8 {
        let carry = self.registers.f.carry as u8;
        let a = self.registers.a;

        let (temp, overflow1) = a.overflowing_sub(value);
        let (result, overflow2) = temp.overflowing_sub(carry);

        self.registers.f.zero = result == 0;
        self.registers.f.subtract = true;
        self.registers.f.carry = overflow1 || overflow2;
        self.registers.f.half_carry = (a & 0xF) < (value & 0xF) + carry;

        result
    }
}