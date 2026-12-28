use std::io;
use binary_reader::BinaryReader;
use crate::{read::read::Read, save::common::save_slot::parse_slot_or_fallback, write::write::Write};
use super::{save_header::SaveHeader, save_slot::PCSaveSlot, user_data_10::UserData10, user_data_11::PcUserData11};

pub struct PCSave {
    pub header: SaveHeader,
    pub save_slots: Vec<PCSaveSlot>,
    pub user_data_10: UserData10,
    pub user_data_11: PcUserData11,
    pub warnings: Vec<String>,
}
impl Default for PCSave {
    fn default() -> Self {
        Self {
            header: SaveHeader::default(),
            save_slots: vec![PCSaveSlot::default(); 0xA],
            user_data_10: UserData10::default(),
            user_data_11: PcUserData11::default(),
            warnings: Vec::new(),
        }
    }
}
impl Read for PCSave {
    fn read(br: &mut BinaryReader) -> Result<Self, io::Error> {
        let mut save = PCSave::default();

        save.header = SaveHeader::read(br)?;

        for i in 0..0xA {
            let mut checksum = [0u8; 0x10];
            checksum.copy_from_slice(br.read_bytes(0x10)?);
            let raw = br.read_bytes(0x280000)?.to_vec();
            let (slot, warning) = parse_slot_or_fallback(raw);
            if let Some(msg) = warning {
                save.warnings.push(format!(
                    "Slot {} could not be fully read ({}); its original data will be preserved.",
                    i + 1,
                    msg
                ));
            }
            save.save_slots[i] = PCSaveSlot { checksum, save_slot: slot };
        }

        save.user_data_10 = UserData10::read(br)?;
        save.user_data_11 = PcUserData11::read(br)?;
        
        Ok(save)
    }
}
impl Write for PCSave {
    fn write(&self) -> Result<Vec<u8>, io::Error> {
        let mut bytes: Vec<u8> = Vec::new();

        // Header
        bytes.extend(self.header.write()?);

        for i in 0..0xA {
            bytes.extend(self.save_slots[i].write()?)
        }

        bytes.extend(self.user_data_10.write()?);
        bytes.extend(self.user_data_11.write()?);

        Ok(bytes)
    }
}
