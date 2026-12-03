use crate::registers::Registers;
use crate::bus::MemoryBus;
use crate::instructions::{ArithmeticTarget, Instruction};

// Custom made CPU "Sharp LR35902" aka "SM83"
// CPU
pub struct CPU {
    registers: Registers,   // A,B,C,D,E,F,H,L
    pc: u16,                // program counter
    sp: u16,                // stack pointer
    bus: MemoryBus,         // memory goes through here
}

// ----------------- Executing CPU instructions -----------------//

impl CPU {

    //----------------- 8-Bit arithmetic instructions -----------------//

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

            Instruction::CP(target) => {
                let value = self.read_target(target);
                self.cp(value);
            }

            Instruction::DEC(target) => {
                let value = self.read_target(target);
                let result = self.dec(value);
                self.write_target(target, result);
            }

            Instruction::INC(target) => {
                let value = self.read_target(target);
                let result = self.inc(value);
                self.write_target(target, result);
            }

    //----------------- Bitwise Logic -----------------//
            
            Instruction::AND(target) => {
                let value = self.read_target(target);
                self.registers.a = self.and(value);
            }

            Instruction::CPL() => {
                self.cpl();
            }

            Instruction::OR(target) => {
                let value = self.read_target(target);
                self.registers.a = self.or(value);
            }

            Instruction::XOR(target) => {
                let value = self.read_target(target);
                self.registers.a = self.xor(value);
            }
            
        }
    }

// ----------------- Read and Write Register values -----------------//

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

    // write 8-bit value back to target (needed for INC and DEC)
    fn write_target(&mut self, target: ArithmeticTarget, value: u8) {
        match target {
            ArithmeticTarget::A => self.registers.a = value,
            ArithmeticTarget::B => self.registers.b = value,
            ArithmeticTarget::C => self.registers.c = value,
            ArithmeticTarget::D => self.registers.d = value,
            ArithmeticTarget::E => self.registers.e = value,
            ArithmeticTarget::H => self.registers.h = value,
            ArithmeticTarget::L => self.registers.l = value,
            ArithmeticTarget::HL => self.bus.write_byte(self.registers.get_hl(), value),
            ArithmeticTarget::N8 => panic!("can't write to an immediate value"),
        }
    }

    fn read_next_byte(&mut self) -> u8 {
        let byte = self.bus.read_byte(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }

//----------------- Instruction logic -----------------//

//----------------- 8-Bit Arithmetic -----------------//

    // ADD, add value to A
    fn add(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_add(value);

        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = did_overflow;
        self.registers.f.half_carry = (self.registers.a & 0xF) + (value & 0xF) > 0xF;

        new_value
    }

    // SUB, subtract value from A
    fn sub(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_sub(value);

        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = true;
        self.registers.f.carry = did_overflow;
        self.registers.f.half_carry = (self.registers.a & 0xF) < (value & 0xF);

        new_value
    }

    // ADC, add value plus carry flag to A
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

    // SBC, subtract value and the carry flag from A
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

    // CP, compare A to value, like SUB but only sets flags accordingly
    fn cp(&mut self, value: u8) {
        let _ = self.sub(value);
    }

    // DEC, decrements the value by 1
    fn dec(&mut self, value: u8) -> u8 {
        let result = value.wrapping_sub(1);

        self.registers.f.zero = result == 0;
        self.registers.f.subtract = true;
        self.registers.f.half_carry = (value & 0xF) == 0x0;

        result
    }

    // INC, increments the value by 1
    fn inc(&mut self, value: u8) -> u8 {
        let result = value.wrapping_add(1);

        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = (value & 0xF) == 0xF;

        result
    }

    //----------------- Bitwise Logic -----------------//

    fn and(&mut self, value: u8) -> u8 {
        let result = self.registers.a & value;

        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = true;
        self.registers.f.carry = false;

        result
    }

    fn cpl(&mut self) {
        self.registers.a = !self.registers.a;
        self.registers.f.subtract = true;
        self.registers.f.half_carry = true;
    }

    fn or(&mut self, value: u8) -> u8 {
        let result= self.registers.a | value;
        
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = false;
        
        result
    }

    fn xor(&mut self, value: u8) -> u8{
        let result = self.registers.a ^ value;
        
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = false;

        result
    }

    //----------------- 16-Bit Arithmetic -----------------//
}