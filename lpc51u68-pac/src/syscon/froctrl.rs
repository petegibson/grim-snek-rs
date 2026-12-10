#[doc = "Register `FROCTRL` reader"]
pub type R = crate::R<FroctrlSpec>;
#[doc = "Register `FROCTRL` writer"]
pub type W = crate::W<FroctrlSpec>;
#[doc = "Field `TRIM` reader - This value is factory trimmed to account for bias and temperature compensation. The value should not be changed by software. Also see the WRTRIM bit description."]
pub type TrimR = crate::FieldReader<u16>;
#[doc = "Field `TRIM` writer - This value is factory trimmed to account for bias and temperature compensation. The value should not be changed by software. Also see the WRTRIM bit description."]
pub type TrimW<'a, REG> = crate::FieldWriter<'a, REG, 14, u16>;
#[doc = "Select the fro_hf output frequency. This bit can only be changed by software when the WRTRIM bit = 1. Note that the factory trim values are for the 96 MHz FRO only.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel {
    #[doc = "0: 48 MHz"]
    Frq48Mhz = 0,
    #[doc = "1: 96 MHz"]
    Frq96Mhz = 1,
}
impl From<Sel> for bool {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL` reader - Select the fro_hf output frequency. This bit can only be changed by software when the WRTRIM bit = 1. Note that the factory trim values are for the 96 MHz FRO only."]
pub type SelR = crate::BitReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel {
        match self.bits {
            false => Sel::Frq48Mhz,
            true => Sel::Frq96Mhz,
        }
    }
    #[doc = "48 MHz"]
    #[inline(always)]
    pub fn is_frq_48_mhz(&self) -> bool {
        *self == Sel::Frq48Mhz
    }
    #[doc = "96 MHz"]
    #[inline(always)]
    pub fn is_frq_96_mhz(&self) -> bool {
        *self == Sel::Frq96Mhz
    }
}
#[doc = "Field `SEL` writer - Select the fro_hf output frequency. This bit can only be changed by software when the WRTRIM bit = 1. Note that the factory trim values are for the 96 MHz FRO only."]
pub type SelW<'a, REG> = crate::BitWriter<'a, REG, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "48 MHz"]
    #[inline(always)]
    pub fn frq_48_mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Frq48Mhz)
    }
    #[doc = "96 MHz"]
    #[inline(always)]
    pub fn frq_96_mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Frq96Mhz)
    }
}
#[doc = "Field `FREQTRIM` reader - Frequency trim. Boot code configures this to a device-specific factory trim value for the 48 MHz FRO. If USBCLKADJ = 1, this field is read-only and provides the value resulting from USB rate adjustment. See the USBMODCFG flag regarding reading this field. Application code may adjust this field when USBCLKADJ = 0. A single step of FREQTRIM is roughly equivalent to 0.1% of the selected FRO frequency."]
pub type FreqtrimR = crate::FieldReader;
#[doc = "Field `FREQTRIM` writer - Frequency trim. Boot code configures this to a device-specific factory trim value for the 48 MHz FRO. If USBCLKADJ = 1, this field is read-only and provides the value resulting from USB rate adjustment. See the USBMODCFG flag regarding reading this field. Application code may adjust this field when USBCLKADJ = 0. A single step of FREQTRIM is roughly equivalent to 0.1% of the selected FRO frequency."]
pub type FreqtrimW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "USB clock adjust mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usbclkadj {
    #[doc = "0: Normal operation."]
    Normal = 0,
    #[doc = "1: Automatic USB rate adjustment mode. If the USB FS device peripheral is enabled and connected to a USB host, it provides clock adjustment information to the FRO based on SOF packets. USB rate adjustment requires a number of cycles to take place. the USBMODCHG bit (see below) indicates when initial adjustment is complete, and when later adjustments are in progress. software must not alter TRIM and FREQTRIM while USBCLKADJ = 1. see USBCLKADJ usage notes below this table."]
    AutoUsbAdjust = 1,
}
impl From<Usbclkadj> for bool {
    #[inline(always)]
    fn from(variant: Usbclkadj) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `USBCLKADJ` reader - USB clock adjust mode."]
pub type UsbclkadjR = crate::BitReader<Usbclkadj>;
impl UsbclkadjR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Usbclkadj {
        match self.bits {
            false => Usbclkadj::Normal,
            true => Usbclkadj::AutoUsbAdjust,
        }
    }
    #[doc = "Normal operation."]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == Usbclkadj::Normal
    }
    #[doc = "Automatic USB rate adjustment mode. If the USB FS device peripheral is enabled and connected to a USB host, it provides clock adjustment information to the FRO based on SOF packets. USB rate adjustment requires a number of cycles to take place. the USBMODCHG bit (see below) indicates when initial adjustment is complete, and when later adjustments are in progress. software must not alter TRIM and FREQTRIM while USBCLKADJ = 1. see USBCLKADJ usage notes below this table."]
    #[inline(always)]
    pub fn is_auto_usb_adjust(&self) -> bool {
        *self == Usbclkadj::AutoUsbAdjust
    }
}
#[doc = "Field `USBCLKADJ` writer - USB clock adjust mode."]
pub type UsbclkadjW<'a, REG> = crate::BitWriter<'a, REG, Usbclkadj>;
impl<'a, REG> UsbclkadjW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Normal operation."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut crate::W<REG> {
        self.variant(Usbclkadj::Normal)
    }
    #[doc = "Automatic USB rate adjustment mode. If the USB FS device peripheral is enabled and connected to a USB host, it provides clock adjustment information to the FRO based on SOF packets. USB rate adjustment requires a number of cycles to take place. the USBMODCHG bit (see below) indicates when initial adjustment is complete, and when later adjustments are in progress. software must not alter TRIM and FREQTRIM while USBCLKADJ = 1. see USBCLKADJ usage notes below this table."]
    #[inline(always)]
    pub fn auto_usb_adjust(self) -> &'a mut crate::W<REG> {
        self.variant(Usbclkadj::AutoUsbAdjust)
    }
}
#[doc = "Field `USBMODCHG` reader - USB Mode value Change flag. When 1, indicates that the USB trim is currently being updated (or is still starting up) and software should wait to read FREQTRIM. Update occurs at most once per millisecond."]
pub type UsbmodchgR = crate::BitReader;
#[doc = "Field `USBMODCHG` writer - USB Mode value Change flag. When 1, indicates that the USB trim is currently being updated (or is still starting up) and software should wait to read FREQTRIM. Update occurs at most once per millisecond."]
pub type UsbmodchgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "High speed clock enable. Allows disabling the highs-speed FRO output if it is not needed.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hspdclk {
    #[doc = "0: The high-speed FRO output is disabled."]
    Disabled = 0,
    #[doc = "1: The selected high-speed FRO output (48 MHz or 96 MHz) is enabled."]
    Enabled = 1,
}
impl From<Hspdclk> for bool {
    #[inline(always)]
    fn from(variant: Hspdclk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HSPDCLK` reader - High speed clock enable. Allows disabling the highs-speed FRO output if it is not needed."]
pub type HspdclkR = crate::BitReader<Hspdclk>;
impl HspdclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hspdclk {
        match self.bits {
            false => Hspdclk::Disabled,
            true => Hspdclk::Enabled,
        }
    }
    #[doc = "The high-speed FRO output is disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Hspdclk::Disabled
    }
    #[doc = "The selected high-speed FRO output (48 MHz or 96 MHz) is enabled."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Hspdclk::Enabled
    }
}
#[doc = "Field `HSPDCLK` writer - High speed clock enable. Allows disabling the highs-speed FRO output if it is not needed."]
pub type HspdclkW<'a, REG> = crate::BitWriter<'a, REG, Hspdclk>;
impl<'a, REG> HspdclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The high-speed FRO output is disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Hspdclk::Disabled)
    }
    #[doc = "The selected high-speed FRO output (48 MHz or 96 MHz) is enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Hspdclk::Enabled)
    }
}
#[doc = "Field `WRTRIM` reader - Write Trim value. Must be written to 1 to modify the SEL or TRIM fields, during the same write. This bit always reads as 0."]
pub type WrtrimR = crate::BitReader;
#[doc = "Field `WRTRIM` writer - Write Trim value. Must be written to 1 to modify the SEL or TRIM fields, during the same write. This bit always reads as 0."]
pub type WrtrimW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:13 - This value is factory trimmed to account for bias and temperature compensation. The value should not be changed by software. Also see the WRTRIM bit description."]
    #[inline(always)]
    pub fn trim(&self) -> TrimR {
        TrimR::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bit 14 - Select the fro_hf output frequency. This bit can only be changed by software when the WRTRIM bit = 1. Note that the factory trim values are for the 96 MHz FRO only."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 16:23 - Frequency trim. Boot code configures this to a device-specific factory trim value for the 48 MHz FRO. If USBCLKADJ = 1, this field is read-only and provides the value resulting from USB rate adjustment. See the USBMODCFG flag regarding reading this field. Application code may adjust this field when USBCLKADJ = 0. A single step of FREQTRIM is roughly equivalent to 0.1% of the selected FRO frequency."]
    #[inline(always)]
    pub fn freqtrim(&self) -> FreqtrimR {
        FreqtrimR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - USB clock adjust mode."]
    #[inline(always)]
    pub fn usbclkadj(&self) -> UsbclkadjR {
        UsbclkadjR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - USB Mode value Change flag. When 1, indicates that the USB trim is currently being updated (or is still starting up) and software should wait to read FREQTRIM. Update occurs at most once per millisecond."]
    #[inline(always)]
    pub fn usbmodchg(&self) -> UsbmodchgR {
        UsbmodchgR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 30 - High speed clock enable. Allows disabling the highs-speed FRO output if it is not needed."]
    #[inline(always)]
    pub fn hspdclk(&self) -> HspdclkR {
        HspdclkR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Write Trim value. Must be written to 1 to modify the SEL or TRIM fields, during the same write. This bit always reads as 0."]
    #[inline(always)]
    pub fn wrtrim(&self) -> WrtrimR {
        WrtrimR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:13 - This value is factory trimmed to account for bias and temperature compensation. The value should not be changed by software. Also see the WRTRIM bit description."]
    #[inline(always)]
    pub fn trim(&mut self) -> TrimW<'_, FroctrlSpec> {
        TrimW::new(self, 0)
    }
    #[doc = "Bit 14 - Select the fro_hf output frequency. This bit can only be changed by software when the WRTRIM bit = 1. Note that the factory trim values are for the 96 MHz FRO only."]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, FroctrlSpec> {
        SelW::new(self, 14)
    }
    #[doc = "Bits 16:23 - Frequency trim. Boot code configures this to a device-specific factory trim value for the 48 MHz FRO. If USBCLKADJ = 1, this field is read-only and provides the value resulting from USB rate adjustment. See the USBMODCFG flag regarding reading this field. Application code may adjust this field when USBCLKADJ = 0. A single step of FREQTRIM is roughly equivalent to 0.1% of the selected FRO frequency."]
    #[inline(always)]
    pub fn freqtrim(&mut self) -> FreqtrimW<'_, FroctrlSpec> {
        FreqtrimW::new(self, 16)
    }
    #[doc = "Bit 24 - USB clock adjust mode."]
    #[inline(always)]
    pub fn usbclkadj(&mut self) -> UsbclkadjW<'_, FroctrlSpec> {
        UsbclkadjW::new(self, 24)
    }
    #[doc = "Bit 25 - USB Mode value Change flag. When 1, indicates that the USB trim is currently being updated (or is still starting up) and software should wait to read FREQTRIM. Update occurs at most once per millisecond."]
    #[inline(always)]
    pub fn usbmodchg(&mut self) -> UsbmodchgW<'_, FroctrlSpec> {
        UsbmodchgW::new(self, 25)
    }
    #[doc = "Bit 30 - High speed clock enable. Allows disabling the highs-speed FRO output if it is not needed."]
    #[inline(always)]
    pub fn hspdclk(&mut self) -> HspdclkW<'_, FroctrlSpec> {
        HspdclkW::new(self, 30)
    }
    #[doc = "Bit 31 - Write Trim value. Must be written to 1 to modify the SEL or TRIM fields, during the same write. This bit always reads as 0."]
    #[inline(always)]
    pub fn wrtrim(&mut self) -> WrtrimW<'_, FroctrlSpec> {
        WrtrimW::new(self, 31)
    }
}
#[doc = "FRO oscillator control\n\nYou can [`read`](crate::Reg::read) this register and get [`froctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`froctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FroctrlSpec;
impl crate::RegisterSpec for FroctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`froctrl::R`](R) reader structure"]
impl crate::Readable for FroctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`froctrl::W`](W) writer structure"]
impl crate::Writable for FroctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FROCTRL to value 0x4000_4000"]
impl crate::Resettable for FroctrlSpec {
    const RESET_VALUE: u32 = 0x4000_4000;
}
