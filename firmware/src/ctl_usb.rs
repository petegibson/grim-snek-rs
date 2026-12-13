//! USB HID interface for the host control protocol (`da2_logic::ctl`).
//!
//! A minimal HID class: feature reports over the control pipe, answered
//! immediately (GET_REPORT needs that; usbd-hid does not support it). The
//! interrupt IN endpoint carries the event report (`da2_logic::ctl::event`).

use da2_logic::ctl::{Ctl, MAX_REPORT, REPORT_DESCRIPTOR};
use usb_device::class_prelude::*;
use usb_device::control::{Recipient, Request, RequestType};

const HID_CLASS: u8 = 0x03;
const DESC_HID: u8 = 0x21;
const DESC_REPORT: u8 = 0x22;
const GET_REPORT: u8 = 0x01;
const SET_IDLE: u8 = 0x0A;
const SET_REPORT: u8 = 0x09;
const FEATURE: u8 = 3;

pub struct CtlHid<'a, B: UsbBus> {
    interface: InterfaceNumber,
    ep_in: EndpointIn<'a, B>,
    pub ctl: Ctl,
}

impl<'a, B: UsbBus> CtlHid<'a, B> {
    pub fn new(alloc: &'a UsbBusAllocator<B>, ctl: Ctl) -> Self {
        Self {
            interface: alloc.interface(),
            ep_in: alloc.interrupt(8, 10),
            ctl,
        }
    }

    /// Queues an input report; `WouldBlock` while the previous one has not
    /// been read (a host that has the interface open polls it).
    pub fn send_event(&mut self, report: &[u8]) -> usb_device::Result<usize> {
        self.ep_in.write(report)
    }

    fn hid_descriptor() -> [u8; 7] {
        let len = (REPORT_DESCRIPTOR.len() as u16).to_le_bytes();
        // bcdHID 1.11, no country, one report descriptor.
        [0x11, 0x01, 0x00, 0x01, DESC_REPORT, len[0], len[1]]
    }

    fn ours(&self, req: &Request) -> bool {
        req.recipient == Recipient::Interface && req.index == u16::from(u8::from(self.interface))
    }
}

impl<B: UsbBus> UsbClass<B> for CtlHid<'_, B> {
    fn get_configuration_descriptors(&self, w: &mut DescriptorWriter) -> usb_device::Result<()> {
        w.interface(self.interface, HID_CLASS, 0, 0)?;
        w.write(DESC_HID, &Self::hid_descriptor())?;
        w.endpoint(&self.ep_in)
    }

    fn control_in(&mut self, xfer: ControlIn<B>) {
        let req = *xfer.request();
        if !self.ours(&req) {
            return;
        }
        match (req.request_type, req.request) {
            (RequestType::Standard, Request::GET_DESCRIPTOR) => match (req.value >> 8) as u8 {
                DESC_REPORT => {
                    let _ = xfer.accept_with_static(REPORT_DESCRIPTOR);
                }
                DESC_HID => {
                    let _ = xfer.accept_with(&Self::hid_descriptor());
                }
                _ => {}
            },
            (RequestType::Class, GET_REPORT) => {
                let mut buf = [0u8; MAX_REPORT];
                let kind = (req.value >> 8) as u8;
                match self.ctl.get_report(req.value as u8, &mut buf) {
                    Some(n) if kind == FEATURE => {
                        let _ = xfer.accept_with(&buf[..n]);
                    }
                    _ => {
                        let _ = xfer.reject();
                    }
                }
            }
            _ => {}
        }
    }

    fn control_out(&mut self, xfer: ControlOut<B>) {
        let req = *xfer.request();
        if !self.ours(&req) || req.request_type != RequestType::Class {
            return;
        }
        match req.request {
            SET_IDLE => {
                let _ = xfer.accept();
            }
            SET_REPORT => {
                let ok = (req.value >> 8) as u8 == FEATURE
                    && self.ctl.set_report(req.value as u8, xfer.data());
                let _ = if ok { xfer.accept() } else { xfer.reject() };
            }
            _ => {
                let _ = xfer.reject();
            }
        }
    }
}
