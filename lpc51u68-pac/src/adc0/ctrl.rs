#[doc = "Register `CTRL` reader"]
pub type R = crate::R<CtrlSpec>;
#[doc = "Register `CTRL` writer"]
pub type W = crate::W<CtrlSpec>;
#[doc = "Field `CLKDIV` reader - In synchronous mode only, the system clock is divided by this value plus one to produce the clock for the ADC converter, which should be less than or equal to 72 MHz. Typically, software should program the smallest value in this field that yields this maximum clock rate or slightly less, but in certain cases (such as a high-impedance analog source) a slower clock may be desirable. This field is ignored in the asynchronous operating mode."]
pub type ClkdivR = crate::FieldReader;
#[doc = "Field `CLKDIV` writer - In synchronous mode only, the system clock is divided by this value plus one to produce the clock for the ADC converter, which should be less than or equal to 72 MHz. Typically, software should program the smallest value in this field that yields this maximum clock rate or slightly less, but in certain cases (such as a high-impedance analog source) a slower clock may be desirable. This field is ignored in the asynchronous operating mode."]
pub type ClkdivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Select clock mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asynmode {
    #[doc = "0: Synchronous mode. The ADC clock is derived from the system clock based on the divide value selected in the CLKDIV field. The ADC clock will be started in a controlled fashion in response to a trigger to eliminate any uncertainty in the launching of an ADC conversion in response to any synchronous (on-chip) trigger. In Synchronous mode with the SYNCBYPASS bit (in a sequence control register) set, sampling of the ADC input and start of conversion will initiate 2 system clocks after the leading edge of a (synchronous) trigger pulse."]
    SynchronousMode = 0,
    #[doc = "1: Asynchronous mode. The ADC clock is based on the output of the ADC clock divider ADCCLKSEL in the SYSCON block."]
    AsynchronousMode = 1,
}
impl From<Asynmode> for bool {
    #[inline(always)]
    fn from(variant: Asynmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ASYNMODE` reader - Select clock mode."]
pub type AsynmodeR = crate::BitReader<Asynmode>;
impl AsynmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Asynmode {
        match self.bits {
            false => Asynmode::SynchronousMode,
            true => Asynmode::AsynchronousMode,
        }
    }
    #[doc = "Synchronous mode. The ADC clock is derived from the system clock based on the divide value selected in the CLKDIV field. The ADC clock will be started in a controlled fashion in response to a trigger to eliminate any uncertainty in the launching of an ADC conversion in response to any synchronous (on-chip) trigger. In Synchronous mode with the SYNCBYPASS bit (in a sequence control register) set, sampling of the ADC input and start of conversion will initiate 2 system clocks after the leading edge of a (synchronous) trigger pulse."]
    #[inline(always)]
    pub fn is_synchronous_mode(&self) -> bool {
        *self == Asynmode::SynchronousMode
    }
    #[doc = "Asynchronous mode. The ADC clock is based on the output of the ADC clock divider ADCCLKSEL in the SYSCON block."]
    #[inline(always)]
    pub fn is_asynchronous_mode(&self) -> bool {
        *self == Asynmode::AsynchronousMode
    }
}
#[doc = "Field `ASYNMODE` writer - Select clock mode."]
pub type AsynmodeW<'a, REG> = crate::BitWriter<'a, REG, Asynmode>;
impl<'a, REG> AsynmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Synchronous mode. The ADC clock is derived from the system clock based on the divide value selected in the CLKDIV field. The ADC clock will be started in a controlled fashion in response to a trigger to eliminate any uncertainty in the launching of an ADC conversion in response to any synchronous (on-chip) trigger. In Synchronous mode with the SYNCBYPASS bit (in a sequence control register) set, sampling of the ADC input and start of conversion will initiate 2 system clocks after the leading edge of a (synchronous) trigger pulse."]
    #[inline(always)]
    pub fn synchronous_mode(self) -> &'a mut crate::W<REG> {
        self.variant(Asynmode::SynchronousMode)
    }
    #[doc = "Asynchronous mode. The ADC clock is based on the output of the ADC clock divider ADCCLKSEL in the SYSCON block."]
    #[inline(always)]
    pub fn asynchronous_mode(self) -> &'a mut crate::W<REG> {
        self.variant(Asynmode::AsynchronousMode)
    }
}
#[doc = "The number of bits of ADC resolution. Accuracy can be reduced to achieve higher conversion rates. A single conversion (including one conversion in a burst or sequence) requires the selected number of bits of resolution plus 3 ADC clocks. This field must only be altered when the ADC is fully idle. Changing it during any kind of ADC operation may have unpredictable results. ADC clock frequencies for various resolutions must not exceed: - 5x the system clock rate for 12-bit resolution - 4.3x the system clock rate for 10-bit resolution - 3.6x the system clock for 8-bit resolution - 3x the bus clock rate for 6-bit resolution\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Resol {
    #[doc = "0: 6-bit resolution. An ADC conversion requires 9 ADC clocks, plus any clocks specified by the TSAMP field."]
    Resolution6Bit = 0,
    #[doc = "1: 8-bit resolution. An ADC conversion requires 11 ADC clocks, plus any clocks specified by the TSAMP field."]
    Resolution8Bit = 1,
    #[doc = "2: 10-bit resolution. An ADC conversion requires 13 ADC clocks, plus any clocks specified by the TSAMP field."]
    Resolution10Bit = 2,
    #[doc = "3: 12-bit resolution. An ADC conversion requires 15 ADC clocks, plus any clocks specified by the TSAMP field."]
    Resolution12Bit = 3,
}
impl From<Resol> for u8 {
    #[inline(always)]
    fn from(variant: Resol) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Resol {
    type Ux = u8;
}
impl crate::IsEnum for Resol {}
#[doc = "Field `RESOL` reader - The number of bits of ADC resolution. Accuracy can be reduced to achieve higher conversion rates. A single conversion (including one conversion in a burst or sequence) requires the selected number of bits of resolution plus 3 ADC clocks. This field must only be altered when the ADC is fully idle. Changing it during any kind of ADC operation may have unpredictable results. ADC clock frequencies for various resolutions must not exceed: - 5x the system clock rate for 12-bit resolution - 4.3x the system clock rate for 10-bit resolution - 3.6x the system clock for 8-bit resolution - 3x the bus clock rate for 6-bit resolution"]
pub type ResolR = crate::FieldReader<Resol>;
impl ResolR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Resol {
        match self.bits {
            0 => Resol::Resolution6Bit,
            1 => Resol::Resolution8Bit,
            2 => Resol::Resolution10Bit,
            3 => Resol::Resolution12Bit,
            _ => unreachable!(),
        }
    }
    #[doc = "6-bit resolution. An ADC conversion requires 9 ADC clocks, plus any clocks specified by the TSAMP field."]
    #[inline(always)]
    pub fn is_resolution_6_bit(&self) -> bool {
        *self == Resol::Resolution6Bit
    }
    #[doc = "8-bit resolution. An ADC conversion requires 11 ADC clocks, plus any clocks specified by the TSAMP field."]
    #[inline(always)]
    pub fn is_resolution_8_bit(&self) -> bool {
        *self == Resol::Resolution8Bit
    }
    #[doc = "10-bit resolution. An ADC conversion requires 13 ADC clocks, plus any clocks specified by the TSAMP field."]
    #[inline(always)]
    pub fn is_resolution_10_bit(&self) -> bool {
        *self == Resol::Resolution10Bit
    }
    #[doc = "12-bit resolution. An ADC conversion requires 15 ADC clocks, plus any clocks specified by the TSAMP field."]
    #[inline(always)]
    pub fn is_resolution_12_bit(&self) -> bool {
        *self == Resol::Resolution12Bit
    }
}
#[doc = "Field `RESOL` writer - The number of bits of ADC resolution. Accuracy can be reduced to achieve higher conversion rates. A single conversion (including one conversion in a burst or sequence) requires the selected number of bits of resolution plus 3 ADC clocks. This field must only be altered when the ADC is fully idle. Changing it during any kind of ADC operation may have unpredictable results. ADC clock frequencies for various resolutions must not exceed: - 5x the system clock rate for 12-bit resolution - 4.3x the system clock rate for 10-bit resolution - 3.6x the system clock for 8-bit resolution - 3x the bus clock rate for 6-bit resolution"]
pub type ResolW<'a, REG> = crate::FieldWriter<'a, REG, 2, Resol, crate::Safe>;
impl<'a, REG> ResolW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "6-bit resolution. An ADC conversion requires 9 ADC clocks, plus any clocks specified by the TSAMP field."]
    #[inline(always)]
    pub fn resolution_6_bit(self) -> &'a mut crate::W<REG> {
        self.variant(Resol::Resolution6Bit)
    }
    #[doc = "8-bit resolution. An ADC conversion requires 11 ADC clocks, plus any clocks specified by the TSAMP field."]
    #[inline(always)]
    pub fn resolution_8_bit(self) -> &'a mut crate::W<REG> {
        self.variant(Resol::Resolution8Bit)
    }
    #[doc = "10-bit resolution. An ADC conversion requires 13 ADC clocks, plus any clocks specified by the TSAMP field."]
    #[inline(always)]
    pub fn resolution_10_bit(self) -> &'a mut crate::W<REG> {
        self.variant(Resol::Resolution10Bit)
    }
    #[doc = "12-bit resolution. An ADC conversion requires 15 ADC clocks, plus any clocks specified by the TSAMP field."]
    #[inline(always)]
    pub fn resolution_12_bit(self) -> &'a mut crate::W<REG> {
        self.variant(Resol::Resolution12Bit)
    }
}
#[doc = "Bypass Calibration. This bit may be set to avoid the need to calibrate if offset error is not a concern in the application.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypasscal {
    #[doc = "0: Calibrate. The stored calibration value will be applied to the ADC during conversions to compensated for offset error. A calibration cycle must be performed each time the chip is powered-up. Re-calibration may be warranted periodically - especially if operating conditions have changed."]
    Calibrate = 0,
    #[doc = "1: Bypass calibration. Calibration is not utilized. Less time is required when enabling the ADC - particularly following chip power-up. Attempts to launch a calibration cycle are blocked when this bit is set."]
    BypassCalibration = 1,
}
impl From<Bypasscal> for bool {
    #[inline(always)]
    fn from(variant: Bypasscal) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPASSCAL` reader - Bypass Calibration. This bit may be set to avoid the need to calibrate if offset error is not a concern in the application."]
pub type BypasscalR = crate::BitReader<Bypasscal>;
impl BypasscalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypasscal {
        match self.bits {
            false => Bypasscal::Calibrate,
            true => Bypasscal::BypassCalibration,
        }
    }
    #[doc = "Calibrate. The stored calibration value will be applied to the ADC during conversions to compensated for offset error. A calibration cycle must be performed each time the chip is powered-up. Re-calibration may be warranted periodically - especially if operating conditions have changed."]
    #[inline(always)]
    pub fn is_calibrate(&self) -> bool {
        *self == Bypasscal::Calibrate
    }
    #[doc = "Bypass calibration. Calibration is not utilized. Less time is required when enabling the ADC - particularly following chip power-up. Attempts to launch a calibration cycle are blocked when this bit is set."]
    #[inline(always)]
    pub fn is_bypass_calibration(&self) -> bool {
        *self == Bypasscal::BypassCalibration
    }
}
#[doc = "Field `BYPASSCAL` writer - Bypass Calibration. This bit may be set to avoid the need to calibrate if offset error is not a concern in the application."]
pub type BypasscalW<'a, REG> = crate::BitWriter<'a, REG, Bypasscal>;
impl<'a, REG> BypasscalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Calibrate. The stored calibration value will be applied to the ADC during conversions to compensated for offset error. A calibration cycle must be performed each time the chip is powered-up. Re-calibration may be warranted periodically - especially if operating conditions have changed."]
    #[inline(always)]
    pub fn calibrate(self) -> &'a mut crate::W<REG> {
        self.variant(Bypasscal::Calibrate)
    }
    #[doc = "Bypass calibration. Calibration is not utilized. Less time is required when enabling the ADC - particularly following chip power-up. Attempts to launch a calibration cycle are blocked when this bit is set."]
    #[inline(always)]
    pub fn bypass_calibration(self) -> &'a mut crate::W<REG> {
        self.variant(Bypasscal::BypassCalibration)
    }
}
#[doc = "Field `TSAMP` reader - Sample Time. The default sampling period (TSAMP = '000') at the start of each conversion is 2.5 ADC clock periods. Depending on a variety of factors, including operating conditions and the output impedance of the analog source, longer sampling times may be required. See Section 28.7.10. The TSAMP field specifies the number of additional ADC clock cycles, from zero to seven, by which the sample period will be extended. The total conversion time will increase by the same number of clocks. 000 - The sample period will be the default 2.5 ADC clocks. A complete conversion with 12-bits of accuracy will require 15 clocks. 001- The sample period will be extended by one ADC clock to a total of 3.5 clock periods. A complete 12-bit conversion will require 16 clocks. 010 - The sample period will be extended by two clocks to 4.5 ADC clock cycles. A complete 12-bit conversion will require 17 ADC clocks. 111 - The sample period will be extended by seven clocks to 9.5 ADC clock cycles. A complete 12-bit conversion will require 22 ADC clocks."]
pub type TsampR = crate::FieldReader;
#[doc = "Field `TSAMP` writer - Sample Time. The default sampling period (TSAMP = '000') at the start of each conversion is 2.5 ADC clock periods. Depending on a variety of factors, including operating conditions and the output impedance of the analog source, longer sampling times may be required. See Section 28.7.10. The TSAMP field specifies the number of additional ADC clock cycles, from zero to seven, by which the sample period will be extended. The total conversion time will increase by the same number of clocks. 000 - The sample period will be the default 2.5 ADC clocks. A complete conversion with 12-bits of accuracy will require 15 clocks. 001- The sample period will be extended by one ADC clock to a total of 3.5 clock periods. A complete 12-bit conversion will require 16 clocks. 010 - The sample period will be extended by two clocks to 4.5 ADC clock cycles. A complete 12-bit conversion will require 17 ADC clocks. 111 - The sample period will be extended by seven clocks to 9.5 ADC clock cycles. A complete 12-bit conversion will require 22 ADC clocks."]
pub type TsampW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:7 - In synchronous mode only, the system clock is divided by this value plus one to produce the clock for the ADC converter, which should be less than or equal to 72 MHz. Typically, software should program the smallest value in this field that yields this maximum clock rate or slightly less, but in certain cases (such as a high-impedance analog source) a slower clock may be desirable. This field is ignored in the asynchronous operating mode."]
    #[inline(always)]
    pub fn clkdiv(&self) -> ClkdivR {
        ClkdivR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Select clock mode."]
    #[inline(always)]
    pub fn asynmode(&self) -> AsynmodeR {
        AsynmodeR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - The number of bits of ADC resolution. Accuracy can be reduced to achieve higher conversion rates. A single conversion (including one conversion in a burst or sequence) requires the selected number of bits of resolution plus 3 ADC clocks. This field must only be altered when the ADC is fully idle. Changing it during any kind of ADC operation may have unpredictable results. ADC clock frequencies for various resolutions must not exceed: - 5x the system clock rate for 12-bit resolution - 4.3x the system clock rate for 10-bit resolution - 3.6x the system clock for 8-bit resolution - 3x the bus clock rate for 6-bit resolution"]
    #[inline(always)]
    pub fn resol(&self) -> ResolR {
        ResolR::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - Bypass Calibration. This bit may be set to avoid the need to calibrate if offset error is not a concern in the application."]
    #[inline(always)]
    pub fn bypasscal(&self) -> BypasscalR {
        BypasscalR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:14 - Sample Time. The default sampling period (TSAMP = '000') at the start of each conversion is 2.5 ADC clock periods. Depending on a variety of factors, including operating conditions and the output impedance of the analog source, longer sampling times may be required. See Section 28.7.10. The TSAMP field specifies the number of additional ADC clock cycles, from zero to seven, by which the sample period will be extended. The total conversion time will increase by the same number of clocks. 000 - The sample period will be the default 2.5 ADC clocks. A complete conversion with 12-bits of accuracy will require 15 clocks. 001- The sample period will be extended by one ADC clock to a total of 3.5 clock periods. A complete 12-bit conversion will require 16 clocks. 010 - The sample period will be extended by two clocks to 4.5 ADC clock cycles. A complete 12-bit conversion will require 17 ADC clocks. 111 - The sample period will be extended by seven clocks to 9.5 ADC clock cycles. A complete 12-bit conversion will require 22 ADC clocks."]
    #[inline(always)]
    pub fn tsamp(&self) -> TsampR {
        TsampR::new(((self.bits >> 12) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - In synchronous mode only, the system clock is divided by this value plus one to produce the clock for the ADC converter, which should be less than or equal to 72 MHz. Typically, software should program the smallest value in this field that yields this maximum clock rate or slightly less, but in certain cases (such as a high-impedance analog source) a slower clock may be desirable. This field is ignored in the asynchronous operating mode."]
    #[inline(always)]
    pub fn clkdiv(&mut self) -> ClkdivW<'_, CtrlSpec> {
        ClkdivW::new(self, 0)
    }
    #[doc = "Bit 8 - Select clock mode."]
    #[inline(always)]
    pub fn asynmode(&mut self) -> AsynmodeW<'_, CtrlSpec> {
        AsynmodeW::new(self, 8)
    }
    #[doc = "Bits 9:10 - The number of bits of ADC resolution. Accuracy can be reduced to achieve higher conversion rates. A single conversion (including one conversion in a burst or sequence) requires the selected number of bits of resolution plus 3 ADC clocks. This field must only be altered when the ADC is fully idle. Changing it during any kind of ADC operation may have unpredictable results. ADC clock frequencies for various resolutions must not exceed: - 5x the system clock rate for 12-bit resolution - 4.3x the system clock rate for 10-bit resolution - 3.6x the system clock for 8-bit resolution - 3x the bus clock rate for 6-bit resolution"]
    #[inline(always)]
    pub fn resol(&mut self) -> ResolW<'_, CtrlSpec> {
        ResolW::new(self, 9)
    }
    #[doc = "Bit 11 - Bypass Calibration. This bit may be set to avoid the need to calibrate if offset error is not a concern in the application."]
    #[inline(always)]
    pub fn bypasscal(&mut self) -> BypasscalW<'_, CtrlSpec> {
        BypasscalW::new(self, 11)
    }
    #[doc = "Bits 12:14 - Sample Time. The default sampling period (TSAMP = '000') at the start of each conversion is 2.5 ADC clock periods. Depending on a variety of factors, including operating conditions and the output impedance of the analog source, longer sampling times may be required. See Section 28.7.10. The TSAMP field specifies the number of additional ADC clock cycles, from zero to seven, by which the sample period will be extended. The total conversion time will increase by the same number of clocks. 000 - The sample period will be the default 2.5 ADC clocks. A complete conversion with 12-bits of accuracy will require 15 clocks. 001- The sample period will be extended by one ADC clock to a total of 3.5 clock periods. A complete 12-bit conversion will require 16 clocks. 010 - The sample period will be extended by two clocks to 4.5 ADC clock cycles. A complete 12-bit conversion will require 17 ADC clocks. 111 - The sample period will be extended by seven clocks to 9.5 ADC clock cycles. A complete 12-bit conversion will require 22 ADC clocks."]
    #[inline(always)]
    pub fn tsamp(&mut self) -> TsampW<'_, CtrlSpec> {
        TsampW::new(self, 12)
    }
}
#[doc = "ADC Control register. Contains the clock divide value, resolution selection, sampling time selection, and mode controls.\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtrlSpec;
impl crate::RegisterSpec for CtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctrl::R`](R) reader structure"]
impl crate::Readable for CtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctrl::W`](W) writer structure"]
impl crate::Writable for CtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CTRL to value 0x0600"]
impl crate::Resettable for CtrlSpec {
    const RESET_VALUE: u32 = 0x0600;
}
