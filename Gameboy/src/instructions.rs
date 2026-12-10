#[derive(Clone, Copy)]
pub(crate) enum Target8 {
    A, B, C, D, E, H, L,   // 8-bit registers (their values)
    N8,                    // the byte after the opcode

    // memory: the byte at that address is used, Mem goes through Memorybus
    MemHL,                 // [HL]
    MemBC,                 // [BC]
    MemDE,                 // [DE]
    MemHLInc,              // [HL+]
    MemHLDec,              // [HL-]
    MemN16,                // [n16] memory address at the next 2 bytes
    MemHighC,              // [0xFF00 + C]
    MemHighN8,             // [0xFF00 + n8]
}

#[derive(Clone, Copy)]
pub(crate) enum Target16 {
    BC, DE, HL, SP,
}

#[derive(Clone, Copy)]
pub(crate) enum StackTarget {
    AF, BC, DE, HL,
}

pub(crate) enum Condition {
    Z, NZ, C, NC, Always,
}

// CPU SM83 instruction set
pub enum Instruction {

    // 8-Bit arithmetic instructions
    ADD(Target8),               // ADD A, r8 | ADD A, [HL] | ADD A, n8
    SUB(Target8),               // SUB A, r8 | SUB A, [HL] | SUB A, n8
    ADC(Target8),               // ADC A, r8 | ADC A, [HL] | ADC A, n8
    SBC(Target8),               // SBC A, r8 | SBC A, [HL] | SBC A, n8
    CP(Target8),                // CP A, r8 | CP A, [HL] | CP A, n8
    DEC(Target8),               // DEC r8 | DEC [HL]
    INC(Target8),               // INC r8 | INC [HL]

    // Bitwise logic instructions
    AND(Target8),               // AND A, r8 | AND A, [HL] | AND A, n8
    CPL,                        // Bitwise NOT
    OR(Target8),                // A OR r8 | A OR [HL] | A OR n8
    XOR(Target8),               // A XOR r8 | A XOR [HL] | A XOR n8

    // 16-Bit arithmetic instructions
    ADD16(Target16),            // ADD HL, r16
    DEC16(Target16),            // DEC r16
    INC16(Target16),            // INC r16

    // Load instruction
    LD(Target8, Target8),       // LD r8, r8 | LD r8, n8 | ...
    LD16(Target16),             // LD n16, r16, load 16bit num into BC, DE, HL or SP
    LDN16SP,                    // LD [n16], SP
    LDSPHL,                     // LD SP, HL

    // Stack Manipulation    
    PUSH(StackTarget),          // PUSH r16 | PUSH AF
    POP(StackTarget),           // POP r16 | POP AF

    // Jump instructions
    JP(Condition),              // JP n16, jump to address n16, copy n16 into PC
    JPHL,                       // JP HL, jump to address in HL
    JR(Condition),                         // JR n16, relative JUMP to addr n16

    CALL(Condition),            // Call n16, call address n16
    RET(Condition),             // RET, return from subroutine
}