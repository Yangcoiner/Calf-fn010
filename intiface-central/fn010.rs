// Buttplug Rust Source Code File - See https://buttplug.io for more info.
//
// Copyright 2016-2026 Nonpolynomial Labs LLC. All rights reserved.
//
// Licensed under the BSD 3-Clause license. See LICENSE file in the project root
// for full license information.

//! ILLUSIONCLUB FN010 "Belt Rider" (broadcast name `FN010-RX`).
//!
//! BLE layout (vendor private, not part of any existing buttplug protocol):
//!   service  0000ffee-…, write 0000ee01-…, notify 0000ee02-…
//!   handshake: write AF 00, device answers af 00 03 01 00 64 (0x64 = 100 levels)
//!   command:   6 bytes, write-without-response
//!              AC <motor> <on> 00 01 <speed>
//!              motor 01 = vibration, 03 = stroke oscillation
//!              speed 0x1F..0xFF linear

use crate::device::{
  hardware::{Hardware, HardwareCommand, HardwareWriteCmd},
  protocol::{
    ProtocolHandler,
    ProtocolIdentifier,
    ProtocolInitializer,
    generic_protocol_initializer_setup,
  },
};
use async_trait::async_trait;
use buttplug_core::errors::ButtplugDeviceError;
use buttplug_server_device_config::{
  Endpoint,
  ProtocolCommunicationSpecifier,
  ServerDeviceDefinition,
  UserDeviceIdentifier,
};
use std::sync::Arc;
use uuid::{Uuid, uuid};

generic_protocol_initializer_setup!(Fn010, "fn010");

/// yml 里 vibrate 特性的 UUID（握手只需一个指向 tx 端点的特性）。
const FN010_VIBRATE_UUID: Uuid = uuid!("5c3e8a71-2b94-4d6f-a1e3-9b7c4d2f8a01");

const MOTOR_VIBRATE: u8 = 0x01;
const MOTOR_OSCILLATE: u8 = 0x03;

/// 0x1F..0xFF 线性铺满 100 档（1 档 = 0x1F，100 档 = 0xFF）。
const SPEED_MIN: u32 = 0x1F;
const SPEED_MAX: u32 = 0xFF;

fn speed_byte(level: u32) -> u8 {
  if level == 0 {
    return 0;
  }
  let level = level.min(100);
  (SPEED_MIN + (SPEED_MAX - SPEED_MIN) * level / 100) as u8
}

/// AC <motor> <on> 00 01 <speed>
fn frame(motor: u8, level: u32) -> Vec<u8> {
  vec![
    0xAC,
    motor,
    if level > 0 { 0x01 } else { 0x00 },
    0x00,
    0x01,
    speed_byte(level),
  ]
}

#[derive(Default)]
pub struct Fn010Initializer {}

#[async_trait]
impl ProtocolInitializer for Fn010Initializer {
  async fn initialize(
    &mut self,
    hardware: Arc<Hardware>,
    _device_definition: &ServerDeviceDefinition,
  ) -> Result<Arc<dyn ProtocolHandler>, ButtplugDeviceError> {
    // 握手：写 AF 00，设备回 af 00 03 01 00 64。响应本身不用，但必须发，
    // 否则部分固件不接受后续的 AC 帧。
    let handshake = HardwareWriteCmd::new(&[FN010_VIBRATE_UUID], Endpoint::Tx, vec![0xAF, 0x00], false);
    if let Err(e) = hardware.write_value(&handshake).await {
      debug!("FN010 handshake write failed: {:?}", e);
    }
    Ok(Arc::new(Fn010::default()))
  }
}

#[derive(Default)]
pub struct Fn010 {}

impl ProtocolHandler for Fn010 {
  fn handle_output_vibrate_cmd(
    &self,
    _feature_index: u32,
    feature_id: Uuid,
    speed: u32,
  ) -> Result<Vec<HardwareCommand>, ButtplugDeviceError> {
    Ok(vec![
      HardwareWriteCmd::new(
        &[feature_id],
        Endpoint::Tx,
        frame(MOTOR_VIBRATE, speed),
        false,
      )
      .into(),
    ])
  }

  fn handle_output_oscillate_cmd(
    &self,
    _feature_index: u32,
    feature_id: Uuid,
    speed: u32,
  ) -> Result<Vec<HardwareCommand>, ButtplugDeviceError> {
    Ok(vec![
      HardwareWriteCmd::new(
        &[feature_id],
        Endpoint::Tx,
        frame(MOTOR_OSCILLATE, speed),
        false,
      )
      .into(),
    ])
  }
}

#[cfg(test)]
mod test {
  use super::{frame, speed_byte, MOTOR_OSCILLATE, MOTOR_VIBRATE};

  #[test]
  fn speed_byte_maps_100_levels_linearly() {
    assert_eq!(speed_byte(0), 0);
    assert_eq!(speed_byte(100), 0xFF);
    assert_eq!(speed_byte(200), 0xFF, "超过 100 档应被截断");
    // 1 档要高于 0，且落在 0x1F 附近
    let l1 = speed_byte(1);
    assert!(l1 >= 0x1F && l1 <= 0x22, "1 档 = {l1:#04X}");
    // 单调递增
    let mut prev = 0u8;
    for l in 0..=100 {
      let b = speed_byte(l);
      assert!(b >= prev, "档位 {l} 出现回落 {prev:#04X} -> {b:#04X}");
      prev = b;
    }
  }

  #[test]
  fn frame_layout_matches_vendor_protocol() {
    // AC <motor> <on> 00 01 <speed>
    assert_eq!(frame(MOTOR_VIBRATE, 100), vec![0xAC, 0x01, 0x01, 0x00, 0x01, 0xFF]);
    assert_eq!(frame(MOTOR_OSCILLATE, 50), vec![
      0xAC,
      0x03,
      0x01,
      0x00,
      0x01,
      speed_byte(50)
    ]);
    // 0 档 = 关马达（on 字节为 0，速度字节为 0）
    assert_eq!(frame(MOTOR_VIBRATE, 0), vec![0xAC, 0x01, 0x00, 0x00, 0x01, 0x00]);
    assert_eq!(frame(MOTOR_OSCILLATE, 0), vec![0xAC, 0x03, 0x00, 0x00, 0x01, 0x00]);
  }
}
