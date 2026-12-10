//! USB DFU runtime interface for switching from the mouse app to DFU.

use lpc51u68_hal::timer;
use usb_device::{
    bus::{UsbBus, UsbBusAllocator},
    class_prelude::{ControlIn, ControlOut, DescriptorWriter, InterfaceNumber, UsbClass},
    control::{Recipient, Request, RequestType},
};

const DETACH: u8 = 0;
const GET_STATUS: u8 = 3;
const GET_STATE: u8 = 5;
const DETACH_TIMEOUT_MS: u16 = 250;
const ACK_DELAY_US: u32 = 30_000;

pub struct DfuRuntime {
    interface: InterfaceNumber,
    detach_started: Option<u32>,
}

impl DfuRuntime {
    pub fn new<B: UsbBus>(bus: &UsbBusAllocator<B>) -> Self {
        Self {
            interface: bus.interface(),
            detach_started: None,
        }
    }

    pub fn reset_if_requested(&self) {
        if self
            .detach_started
            .is_some_and(|start| timer::now_us().wrapping_sub(start) >= ACK_DELAY_US)
        {
            grim_boot::boot_request::reset_into_dfu();
        }
    }

    fn addressed(&self, request: &Request) -> bool {
        request.request_type == RequestType::Class
            && request.recipient == Recipient::Interface
            && request.index == u16::from(u8::from(self.interface))
    }
}

impl<B: UsbBus> UsbClass<B> for DfuRuntime {
    fn get_configuration_descriptors(
        &self,
        writer: &mut DescriptorWriter,
    ) -> usb_device::Result<()> {
        writer.interface(self.interface, 0xfe, 1, 1)?;
        let timeout = DETACH_TIMEOUT_MS.to_le_bytes();
        // DFU 1.1 runtime. The device will detach itself after acknowledging
        // the request. The actual transfer interface lives in the bootloader.
        writer.write(0x21, &[0x0b, timeout[0], timeout[1], 0, 1, 0x10, 0x01])
    }

    fn control_out(&mut self, transfer: ControlOut<'_, '_, '_, B>) {
        let request = transfer.request();
        if self.addressed(request)
            && request.request == DETACH
            && request.length == 0
            && transfer.accept().is_ok()
            && self.detach_started.is_none()
        {
            self.detach_started = Some(timer::now_us());
        }
    }

    fn control_in(&mut self, transfer: ControlIn<'_, '_, '_, B>) {
        let request = transfer.request();
        if !self.addressed(request) || request.value != 0 {
            return;
        }
        let state = u8::from(self.detach_started.is_some()); // appIDLE / appDETACH
        match request.request {
            GET_STATUS if request.length == 6 => {
                let _ = transfer.accept_with(&[0, 0, 0, 0, state, 0]);
            }
            GET_STATE if request.length == 1 => {
                let _ = transfer.accept_with(&[state]);
            }
            _ => {}
        }
    }
}
