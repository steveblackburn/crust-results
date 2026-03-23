use crate::lzma::packet::LZMAPacket;
use crate::packet_slab::PacketSlab;

#[derive(Clone, Copy, Debug)]
pub struct PacketSlabUndo {
    pub position: usize,
    pub old_packet: LZMAPacket,
}

pub const UNDO_STACK_SIZE: usize = 16;

pub struct PacketSlabUndoStack {
    pub total_count: usize,
    pub count: usize,
    pub stack: [Option<PacketSlabUndo>; UNDO_STACK_SIZE],
    pub heap: Vec<PacketSlabUndo>,
}

impl PacketSlabUndoStack {
    pub fn new() -> Self {
        PacketSlabUndoStack {
            total_count: 0,
            count: 0,
            stack: [None; UNDO_STACK_SIZE],
            heap: Vec::new(),
        }
    }

    pub fn insert(&mut self, undo: PacketSlabUndo) {
        self.total_count += 1;
        if self.count < UNDO_STACK_SIZE {
            self.stack[self.count] = Some(undo);
            self.count += 1;
        } else {
            self.heap.push(undo);
        }
    }

    pub fn apply(&mut self, slab: &mut PacketSlab) {
        // Apply heap overflow back-to-front first
        while let Some(undo) = self.heap.pop() {
            slab.packets[undo.position] = undo.old_packet;
        }
        // Then apply stack
        while self.count > 0 {
            self.count -= 1;
            if let Some(undo) = self.stack[self.count].take() {
                slab.packets[undo.position] = undo.old_packet;
            }
        }
        self.total_count = 0;
    }

    pub fn count(&self) -> usize {
        self.total_count
    }
}
