// memory bus
pub(crate) struct MemoryBus {
    memory: [u8; 0x10000],  // full 64KB address space
}

impl MemoryBus {
    pub(crate) fn read_byte(&self, address: u16) -> u8 {
        self.memory[address as usize]
    }

    pub(crate) fn write_byte(&mut self, address: u16, value: u8) {
        self.memory[address as usize] = value;
    }
}