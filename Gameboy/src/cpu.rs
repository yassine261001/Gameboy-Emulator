use crate::registers::Registers;
use crate::bus::MemoryBus;
use crate::instructions::{Target8, Target16, Instruction};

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
            
    //----------------- 16-Bit arithmetic instructions -----------------//

            Instruction::ADD16(target) => {
                let value = self.read_target16(target);
                let result = self.add16(value);
                self.registers.split_hl(result); // result always into HL
            }

            Instruction::DEC16(target) => {
                let value = self.read_target16(target);
                self.write_target16(target, value.wrapping_sub(1));
            }

            Instruction::INC16(target) => {
                let value = self.read_target16(target);
                self.write_target16(target, value.wrapping_add(1));
            }

    //----------------- Load instructions -----------------//

            Instruction::LD(src, dest) => {

            }

        }
    }

// ----------------- Read and Write Register values -----------------//

    // read 8-bit value from register
    fn read_target(&mut self, target: Target8) -> u8 {
        match target {
            Target8::A => self.registers.a,
            Target8::B => self.registers.b,
            Target8::C => self.registers.c,
            Target8::D => self.registers.d,
            Target8::E => self.registers.e,
            Target8::H => self.registers.h,
            Target8::L => self.registers.l,

            Target8::N8 => self.read_next_byte(),

            Target8::HL => self.bus.read_byte(self.registers.get_hl()),
            Target8::DE => self.bus.read_byte(self.registers.get_de()),
            Target8::BC => self.bus.read_byte(self.registers.get_bc()),

            Target8::HighC => self.bus.read_byte(0xFF00 + self.registers.c as u16),
            
            Target8::HighN8 => {
                let offset = self.read_next_byte() as u16;
                self.bus.read_byte(0xFF00 + offset)
            }
            Target8::HLInc => {
                let hl = self.registers.get_hl();
                self.registers.split_hl(hl.wrapping_add(1));
                self.bus.read_byte(hl)
            }

            Target8::HLDec => {
                let hl = self.registers.get_hl();
                self.registers.split_hl(hl.wrapping_sub(1));
                self.bus.read_byte(hl)
            }

            Target8::N16 => { 
                let address = self.read_next_byte16();
                self.bus.read_byte(address)
            }
        }
    }

    // write 8-bit value back to target register (needed for INC and DEC)
    fn write_target(&mut self, target: Target8, value: u8) {
        match target {
            Target8::A => self.registers.a = value,
            Target8::B => self.registers.b = value,
            Target8::C => self.registers.c = value,
            Target8::D => self.registers.d = value,
            Target8::E => self.registers.e = value,
            Target8::H => self.registers.h = value,
            Target8::L => self.registers.l = value,
            
            Target8::N8 => panic!("can't write to an immediate value"),

            Target8::HL => self.bus.write_byte(self.registers.get_hl(), value),
            Target8::DE => self.bus.write_byte(self.registers.get_de(), value),
            Target8::BC => self.bus.write_byte(self.registers.get_bc(), value),

            Target8::HighC => self.bus.write_byte(0xFF00 + self.registers.c as u16, value),

            Target8::N16 => {
                let address = self.read_next_byte16();
                self.bus.write_byte(address, value);
            }
        }
    }

    // read 16-bit value an instruction works with (pair)
    fn read_target16(&mut self, target: Target16) -> u16 {
        match target {
            Target16::BC => self.registers.get_bc(),
            Target16::DE => self.registers.get_de(),
            Target16::HL => self.registers.get_hl(),
            Target16::SP => self.sp, // plain u16
        }
    }

    // write 16-bit register
    fn write_target16(&mut self, target: Target16, value: u16) {
        match target {
            Target16::BC => self.registers.split_bc(value),
            Target16::DE => self.registers.split_de(value),
            Target16::HL => self.registers.split_hl(value),
            Target16::SP => self.sp = value,
        }
    }

    fn read_next_byte(&mut self) -> u8 {
        let byte = self.bus.read_byte(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }

    fn read_next_byte16(&mut self) -> u16 {
        let low = self.read_next_byte() as u16;
        let high = self.read_next_byte() as u16;
        (high << 8) | low
    }

//-------------------------------------------------------------------------//    
//----------------- Instruction logic / helper functions -----------------//
//-----------------------------------------------------------------------//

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

//------------------- Bitwise Logic -------------------//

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

    fn xor(&mut self, value: u8) -> u8 {
        let result = self.registers.a ^ value;
        
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = false;

        result
    }
    
//----------------- 16-Bit Arithmetic -----------------//

    fn add16(&mut self, value:u16) -> u16 {
        let hl = self.registers.get_hl();
        let (result, did_overflow) = hl.overflowing_add(value);

        self.registers.f.subtract = false;
        self.registers.f.half_carry = (hl & 0x0FFF) + (value & 0x0FFF) > 0x0FFF;
        self.registers.f.carry = did_overflow;
                                               
        result
    }

}