#![no_std]
use serde::{Deserialize, Serialize};

pub const HEADER: [u8; 14] = *b"HELIOS_ESP_NOW";

#[cfg(feature = "strum")]
use strum::IntoEnumIterator;
#[cfg(feature = "strum")]
use strum_macros::{Display, EnumIter};

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "strum", derive(EnumIter, Display))]
pub enum FinCommand {
    EraseFinFlashes,
    ArmFins,
    DisarmFins,
    FinStatus,
}

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "strum", derive(EnumIter, Display))]
pub enum CamCommand {
    StartLiveVideoCam,
    StopLiveVideoCam,
    StartLiveVideoTx,
    StopLiveVideoTx,
}

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq, Debug)]
pub enum FinState {
    Idle,
    Erased,
    Running(u32),
}

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq, Debug)]
pub enum CommandResponse {
    Ok,
    Err,
    FinStatus {
        adc_error_cnt: u32,
        flash_error_cnt: u32,
        state: FinState,
    },
}

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq, Debug)]
pub enum RemoteCommand {
    FinCommand(FinCommand, [bool; 4]),
    CamCommand(CamCommand),
    CamResponse(CommandResponse),
    FinResponse([Option<CommandResponse>; 4]),
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Entity {
    pub name: [u8; 3],
    pub addr: [u8; 6],
}

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq, Debug)]
pub enum MessageType {
    Rollcall,
    Join([u8; 3]),
    Command(RemoteCommand),
    Forward {
        inner: RemoteCommand,
        from: [u8; 6],
        to: [u8; 6],
    },
}

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq, Debug)]
pub struct Message {
    header: [u8; 14],
    pub seq: u32,
    pub ack: u32,
    pub ty: MessageType,
}

impl Message {
    pub fn new(seq: u32, ack: u32, ty: MessageType) -> Self {
        Self {
            header: HEADER,
            seq,
            ack,
            ty,
        }
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq, Debug)]
pub enum FrontendCommand {
    Send(MessageType, [u8; 6]),
    Broadcast(MessageType),
}

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Eq)]
pub enum FrontendResponse {
    Resp(MessageType, [u8; 6]),
    Timeout,
}
