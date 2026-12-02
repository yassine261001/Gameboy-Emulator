#[derive(Clone, Copy)]
pub enum ArithmeticTarget {
    A, B, C, D, E, H, L, // r8, any 8 bit register
    HL, // memory at address HL
    N8, // n8: next byte after opcode
}

// CPU SM83 instruction set
pub enum Instruction {

    // 8-Bit arithmetic instructions
    ADD(ArithmeticTarget),  // ADD A, r8 | ADD A, [HL] | ADD A, n8
    SUB(ArithmeticTarget),  // SUB A, r8 | SUB A, [HL] | SUB A, n8
    ADC(ArithmeticTarget),  // ADC A, r8 | ADC A, [HL] | ADC A, n8
    SBC(ArithmeticTarget),  // SBC A, r8 | SBC A, [HL] | SBC A, n8
    CP(ArithmeticTarget),   // CP A, r8 | CP A, [HL] | CP A, n8
    DEC(ArithmeticTarget),  // DEC r8 | DEC [HL]
    INC(ArithmeticTarget),  // INC r8 | INC [HL]

    // Bitwise logic instructions
    AND(ArithmeticTarget),  // AND A, r8 | AND A, [HL] | AND A, n8
    CPL(ArithmeticTarget),                  // complement accumulator, Bitwise NOT
    OR(ArithmeticTarget),   // A OR r8 | A OR [HL] | A OR n8
    XOR(ArithmeticTarget),  // A XOR r8 | A XOR [HL] | A XOR n8
}