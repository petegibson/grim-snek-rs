#[doc = "Register `FREQMEAS_REF` reader"]
pub type R = crate::R<FreqmeasRefSpec>;
#[doc = "Register `FREQMEAS_REF` writer"]
pub type W = crate::W<FreqmeasRefSpec>;
#[doc = "Field `CLKIN` reader - Clock source number (decimal value) for frequency measure function target clock: 0 = CLK_IN 1 = FRO 12 MHz oscillator 2 = Watchdog oscillator 3 = 32 kHz RTC oscillator 4 = Main clock (see Section 4.5.23) 5 = PIO0_4 6 = PIO0_20 7 = PIO0_24 8 = PIO1_4"]
pub type ClkinR = crate::FieldReader;
#[doc = "Field `CLKIN` writer - Clock source number (decimal value) for frequency measure function target clock: 0 = CLK_IN 1 = FRO 12 MHz oscillator 2 = Watchdog oscillator 3 = 32 kHz RTC oscillator 4 = Main clock (see Section 4.5.23) 5 = PIO0_4 6 = PIO0_20 7 = PIO0_24 8 = PIO1_4"]
pub type ClkinW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - Clock source number (decimal value) for frequency measure function target clock: 0 = CLK_IN 1 = FRO 12 MHz oscillator 2 = Watchdog oscillator 3 = 32 kHz RTC oscillator 4 = Main clock (see Section 4.5.23) 5 = PIO0_4 6 = PIO0_20 7 = PIO0_24 8 = PIO1_4"]
    #[inline(always)]
    pub fn clkin(&self) -> ClkinR {
        ClkinR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Clock source number (decimal value) for frequency measure function target clock: 0 = CLK_IN 1 = FRO 12 MHz oscillator 2 = Watchdog oscillator 3 = 32 kHz RTC oscillator 4 = Main clock (see Section 4.5.23) 5 = PIO0_4 6 = PIO0_20 7 = PIO0_24 8 = PIO1_4"]
    #[inline(always)]
    pub fn clkin(&mut self) -> ClkinW<'_, FreqmeasRefSpec> {
        ClkinW::new(self, 0)
    }
}
#[doc = "Selection for frequency measurement reference clock\n\nYou can [`read`](crate::Reg::read) this register and get [`freqmeas_ref::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freqmeas_ref::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FreqmeasRefSpec;
impl crate::RegisterSpec for FreqmeasRefSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freqmeas_ref::R`](R) reader structure"]
impl crate::Readable for FreqmeasRefSpec {}
#[doc = "`write(|w| ..)` method takes [`freqmeas_ref::W`](W) writer structure"]
impl crate::Writable for FreqmeasRefSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FREQMEAS_REF to value 0x1f"]
impl crate::Resettable for FreqmeasRefSpec {
    const RESET_VALUE: u32 = 0x1f;
}
