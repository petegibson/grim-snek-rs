#[doc = "Register `CLKOUTSELA` reader"]
pub type R = crate::R<ClkoutselaSpec>;
#[doc = "Register `CLKOUTSELA` writer"]
pub type W = crate::W<ClkoutselaSpec>;
#[doc = "CLKOUT clock source selection\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: Main clock (main_clk)"]
    MainClock = 0,
    #[doc = "1: CLKIN (clk_in)"]
    Clkin = 1,
    #[doc = "2: Watchdog oscillator (wdt_clk)"]
    WatchdogOscillator = 2,
    #[doc = "3: FRO 96 or 48 MHz (fro_hf)"]
    FroHf = 3,
    #[doc = "4: PLL output (pll_clk)"]
    SystemPllOutput = 4,
    #[doc = "5: FRO 12 MHz (fro_12m)"]
    Fro12Mhz = 5,
    #[doc = "6: RTC oscillator 32 kHz output (32k_clk)"]
    RtcOscOutput = 6,
    #[doc = "7: None, this may be selected in order to reduce power when no output is needed."]
    None = 7,
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u8;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - CLKOUT clock source selection"]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel {
        match self.bits {
            0 => Sel::MainClock,
            1 => Sel::Clkin,
            2 => Sel::WatchdogOscillator,
            3 => Sel::FroHf,
            4 => Sel::SystemPllOutput,
            5 => Sel::Fro12Mhz,
            6 => Sel::RtcOscOutput,
            7 => Sel::None,
            _ => unreachable!(),
        }
    }
    #[doc = "Main clock (main_clk)"]
    #[inline(always)]
    pub fn is_main_clock(&self) -> bool {
        *self == Sel::MainClock
    }
    #[doc = "CLKIN (clk_in)"]
    #[inline(always)]
    pub fn is_clkin(&self) -> bool {
        *self == Sel::Clkin
    }
    #[doc = "Watchdog oscillator (wdt_clk)"]
    #[inline(always)]
    pub fn is_watchdog_oscillator(&self) -> bool {
        *self == Sel::WatchdogOscillator
    }
    #[doc = "FRO 96 or 48 MHz (fro_hf)"]
    #[inline(always)]
    pub fn is_fro_hf(&self) -> bool {
        *self == Sel::FroHf
    }
    #[doc = "PLL output (pll_clk)"]
    #[inline(always)]
    pub fn is_system_pll_output(&self) -> bool {
        *self == Sel::SystemPllOutput
    }
    #[doc = "FRO 12 MHz (fro_12m)"]
    #[inline(always)]
    pub fn is_fro_12_mhz(&self) -> bool {
        *self == Sel::Fro12Mhz
    }
    #[doc = "RTC oscillator 32 kHz output (32k_clk)"]
    #[inline(always)]
    pub fn is_rtc_osc_output(&self) -> bool {
        *self == Sel::RtcOscOutput
    }
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Sel::None
    }
}
#[doc = "Field `SEL` writer - CLKOUT clock source selection"]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 3, Sel, crate::Safe>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Main clock (main_clk)"]
    #[inline(always)]
    pub fn main_clock(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::MainClock)
    }
    #[doc = "CLKIN (clk_in)"]
    #[inline(always)]
    pub fn clkin(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Clkin)
    }
    #[doc = "Watchdog oscillator (wdt_clk)"]
    #[inline(always)]
    pub fn watchdog_oscillator(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::WatchdogOscillator)
    }
    #[doc = "FRO 96 or 48 MHz (fro_hf)"]
    #[inline(always)]
    pub fn fro_hf(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::FroHf)
    }
    #[doc = "PLL output (pll_clk)"]
    #[inline(always)]
    pub fn system_pll_output(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::SystemPllOutput)
    }
    #[doc = "FRO 12 MHz (fro_12m)"]
    #[inline(always)]
    pub fn fro_12_mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Fro12Mhz)
    }
    #[doc = "RTC oscillator 32 kHz output (32k_clk)"]
    #[inline(always)]
    pub fn rtc_osc_output(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::RtcOscOutput)
    }
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::None)
    }
}
impl R {
    #[doc = "Bits 0:2 - CLKOUT clock source selection"]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - CLKOUT clock source selection"]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, ClkoutselaSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "CLKOUT clock source select A\n\nYou can [`read`](crate::Reg::read) this register and get [`clkoutsela::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkoutsela::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClkoutselaSpec;
impl crate::RegisterSpec for ClkoutselaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clkoutsela::R`](R) reader structure"]
impl crate::Readable for ClkoutselaSpec {}
#[doc = "`write(|w| ..)` method takes [`clkoutsela::W`](W) writer structure"]
impl crate::Writable for ClkoutselaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLKOUTSELA to value 0x07"]
impl crate::Resettable for ClkoutselaSpec {
    const RESET_VALUE: u32 = 0x07;
}
