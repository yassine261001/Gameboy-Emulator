use crate::registers::Registers;
use crate::bus::MemoryBus;
use crate::instructions::{Condition, Instruction, StackTarget, Target8, Target16};

// Custom made CPU "Sharp LR35902" aka "SM83"
// CPU
pub struct CPU {
    registers: Registers,   // A,B,C,D,E,F,H,L
    pc: u16,                // program counter
    sp: u16,                // stack pointer
    bus: MemoryBus,         // memory goes through here
    ime: bool,              // interrupt master enable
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

            Instruction::CPL => {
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

            // read from source, write to destination
            Instruction::LD(dest, src) => {
                let value = self.read_target(src);
                self.write_target(dest, value);
            }

            // load n16 into BC, DE, HL, or SP
            Instruction::LD16(target) => {
                let value = self.read_next_byte16();
                self.write_target16(target, value);
            }

            // split SP into two bytes, store into neighboring addresses
            Instruction::LDN16SP => {
                let address = self.read_next_byte16();
                self.bus.write_byte(address, (self.sp & 0x00FF) as u8);                         // low byte
                self.bus.write_byte(address.wrapping_add(1), ((self.sp & 0xFF00) >> 8) as u8);  // high byte
            }

            Instruction::LDSPHL => {
                self.sp = self.registers.get_hl();
            }

    //----------------- Stack Manipulation -----------------//

            Instruction::PUSH(target) => {
                let value = self.read_stack_target(target);
                self.push(value);
            }

            Instruction::POP(target) => {
                let value = self.pop();
                self.write_stack_target(target, value);
            }

    //----------------- Jump instructions / Subroutine -----------------//

            Instruction::JP(condition) => {
                let address = self.read_next_byte16();
                let should_jump = self.read_condition_flag(condition);

                if should_jump {
                    self.pc = address;
                }
            }

            Instruction::JPHL => {
                let value = self.registers.get_hl();
                self.pc = value;
            }

            Instruction::JR(condition) => {
                let address = self.read_next_byte() as i8;
                let should_jump = self.read_condition_flag(condition);
                
                if should_jump {
                    self.pc = self.pc.wrapping_add_signed(address as i16);
                }
            }

            Instruction::CALL(condition) => {
                let address = self.read_next_byte16();
                let should_call = self.read_condition_flag(condition);

                if should_call {
                    self.push(self.pc);
                    self.pc = address;
                }
            }

            Instruction::RET(condition) => {
                let should_return = self.read_condition_flag(condition);

                if should_return {
                    let address = self.pop();
                    self.pc = address;
                }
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

            Target8::MemHL => self.bus.read_byte(self.registers.get_hl()),
            Target8::MemDE => self.bus.read_byte(self.registers.get_de()),
            Target8::MemBC => self.bus.read_byte(self.registers.get_bc()),

            Target8::MemHighC => self.bus.read_byte(0xFF00 + self.registers.c as u16),
            
            Target8::MemHighN8 => {
                let offset = self.read_next_byte() as u16;
                self.bus.read_byte(0xFF00 + offset)
            }
            Target8::MemHLInc => {
                let hl = self.registers.get_hl();
                self.registers.split_hl(hl.wrapping_add(1));
                self.bus.read_byte(hl)
            }

            Target8::MemHLDec => {
                let hl = self.registers.get_hl();
                self.registers.split_hl(hl.wrapping_sub(1));
                self.bus.read_byte(hl)
            }

            Target8::MemN16 => { 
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

            Target8::MemHL => self.bus.write_byte(self.registers.get_hl(), value),
            Target8::MemDE => self.bus.write_byte(self.registers.get_de(), value),
            Target8::MemBC => self.bus.write_byte(self.registers.get_bc(), value),

            Target8::MemHighC => self.bus.write_byte(0xFF00 + self.registers.c as u16, value),

            Target8::MemHighN8 => {
                let offset = self.read_next_byte() as u16;
                self.bus.write_byte(0xFF00 + offset, value);
            }

            Target8::MemHLInc => {
                let hl = self.registers.get_hl();
                self.registers.split_hl(hl.wrapping_add(1));
                self.bus.write_byte(hl, value);
            }

            Target8::MemHLDec => {
                let hl = self.registers.get_hl();
                self.registers.split_hl(hl.wrapping_sub(1));
                self.bus.write_byte(hl, value);
            }

            Target8::MemN16 => {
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
            Target16::SP => self.sp,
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

    // read program with program counter, one u8 at a time
    fn read_next_byte(&mut self) -> u8 {
        let byte = self.bus.read_byte(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }

    // call read_next_byte() twice and glue together into u16
    fn read_next_byte16(&mut self) -> u16 {
        let low = self.read_next_byte() as u16;
        let high = self.read_next_byte() as u16;
        (high << 8) | low
    }

    // pick register pair (for push/pop)
    fn read_stack_target(&self, target: StackTarget) -> u16 {
        match target {
            StackTarget::AF => self.registers.get_af(),
            StackTarget::BC => self.registers.get_bc(),
            StackTarget::DE => self.registers.get_de(),
            StackTarget::HL => self.registers.get_hl(),
        }
    }

    // write register pair (for push/pop)
    fn write_stack_target(&mut self, target: StackTarget, value: u16) {
        match target {
            StackTarget::AF => self.registers.split_af(value),
            StackTarget::BC => self.registers.split_bc(value),
            StackTarget::DE => self.registers.split_de(value),
            StackTarget::HL => self.registers.split_hl(value),
        }
    }

    fn read_condition_flag(&self, condition: Condition) -> bool {
        match condition {
            Condition::Z => self.registers.f.zero,
            Condition::NZ => !self.registers.f.zero,
            Condition::C => self.registers.f.carry,
            Condition::NC => !self.registers.f.carry,
            Condition::Always => true,
        }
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

    // r8 | [HL] | n8 AND A
    fn and(&mut self, value: u8) -> u8 {
        let result = self.registers.a & value;

        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = true;
        self.registers.f.carry = false;

        result
    }

    // Bitwise NOT A
    fn cpl(&mut self) {
        self.registers.a = !self.registers.a;
        self.registers.f.subtract = true;
        self.registers.f.half_carry = true;
    }

    // r8 | [HL] | n8 OR A
    fn or(&mut self, value: u8) -> u8 {
        let result= self.registers.a | value;
        
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = false;
        
        result
    }

    // r8 | [HL] | n8 XOR A
    fn xor(&mut self, value: u8) -> u8 {
        let result = self.registers.a ^ value;
        
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = false;

        result
    }
    
//----------------- 16-Bit Arithmetic -----------------//

    // add r16 to HL
    fn add16(&mut self, value:u16) -> u16 {
        let hl = self.registers.get_hl();
        let (result, did_overflow) = hl.overflowing_add(value);

        self.registers.f.subtract = false;
        self.registers.f.half_carry = (hl & 0x0FFF) + (value & 0x0FFF) > 0x0FFF;
        self.registers.f.carry = did_overflow;
                                               
        result
    }

//----------------- Stack Manipulation -----------------//

    // push 16-bit value on the stack
    fn push(&mut self, value: u16) {
        let high: u8 = ((value & 0xFF00) >> 8) as u8;
        let low: u8 = (value & 0x00FF) as u8;
    
        // DEC SP
        self.sp = self.sp.wrapping_sub(1);

        // LD [SP], A | B | D | H
        self.bus.write_byte(self.sp, high);

        // DEC SP
        self.sp = self.sp.wrapping_sub(1);

        // LD [SP], F | C | E | L
        self.bus.write_byte(self.sp, low);
    }

    // take 16-bit value off the stack
    fn pop(&mut self) -> u16 {

        // F| C | E | L
        let low = self.bus.read_byte(self.sp) as u16;

        // INC SP
        self.sp = self.sp.wrapping_add(1);

        // A | B | D | H
        let high = self.bus.read_byte(self.sp) as u16;
        
        // INC SP
        self.sp = self.sp.wrapping_add(1);

        // glue back to 16-bit, use it as argument for "write_stack_target()"
        (high << 8) | low

    }

}