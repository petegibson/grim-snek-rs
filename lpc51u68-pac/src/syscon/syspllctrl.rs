#[doc = "Register `SYSPLLCTRL` reader"]
pub type R = crate::R<SyspllctrlSpec>;
#[doc = "Register `SYSPLLCTRL` writer"]
pub type W = crate::W<SyspllctrlSpec>;
#[doc = "Field `SELR` reader - Bandwidth select R value"]
pub type SelrR = crate::FieldReader;
#[doc = "Field `SELR` writer - Bandwidth select R value"]
pub type SelrW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `SELI` reader - Bandwidth select I value."]
pub type SeliR = crate::FieldReader;
#[doc = "Field `SELI` writer - Bandwidth select I value."]
pub type SeliW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `SELP` reader - Bandwidth select P value"]
pub type SelpR = crate::FieldReader;
#[doc = "Field `SELP` writer - Bandwidth select P value"]
pub type SelpW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "PLL bypass control.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypass {
    #[doc = "0: Bypass disabled. PLL CCO is sent to the PLL post-dividers."]
    Disabled = 0,
    #[doc = "1: Bypass enabled. PLL input clock is sent directly to the PLL output (default)."]
    Enabled = 1,
}
impl From<Bypass> for bool {
    #[inline(always)]
    fn from(variant: Bypass) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPASS` reader - PLL bypass control."]
pub type BypassR = crate::BitReader<Bypass>;
impl BypassR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypass {
        match self.bits {
            false => Bypass::Disabled,
            true => Bypass::Enabled,
        }
    }
    #[doc = "Bypass disabled. PLL CCO is sent to the PLL post-dividers."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Bypass::Disabled
    }
    #[doc = "Bypass enabled. PLL input clock is sent directly to the PLL output (default)."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Bypass::Enabled
    }
}
#[doc = "Field `BYPASS` writer - PLL bypass control."]
pub type BypassW<'a, REG> = crate::BitWriter<'a, REG, Bypass>;
impl<'a, REG> BypassW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Bypass disabled. PLL CCO is sent to the PLL post-dividers."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Bypass::Disabled)
    }
    #[doc = "Bypass enabled. PLL input clock is sent directly to the PLL output (default)."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Bypass::Enabled)
    }
}
#[doc = "Bypass feedback clock divide by 2.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypassccodiv2 {
    #[doc = "0: Divide by 2. The CCO feedback clock is divided by 2 in addition to the programmed M divide."]
    DivideBy2 = 0,
    #[doc = "1: Bypass. The CCO feedback clock is divided only by the programmed M divide."]
    Bypass = 1,
}
impl From<Bypassccodiv2> for bool {
    #[inline(always)]
    fn from(variant: Bypassccodiv2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPASSCCODIV2` reader - Bypass feedback clock divide by 2."]
pub type Bypassccodiv2R = crate::BitReader<Bypassccodiv2>;
impl Bypassccodiv2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypassccodiv2 {
        match self.bits {
            false => Bypassccodiv2::DivideBy2,
            true => Bypassccodiv2::Bypass,
        }
    }
    #[doc = "Divide by 2. The CCO feedback clock is divided by 2 in addition to the programmed M divide."]
    #[inline(always)]
    pub fn is_divide_by_2(&self) -> bool {
        *self == Bypassccodiv2::DivideBy2
    }
    #[doc = "Bypass. The CCO feedback clock is divided only by the programmed M divide."]
    #[inline(always)]
    pub fn is_bypass(&self) -> bool {
        *self == Bypassccodiv2::Bypass
    }
}
#[doc = "Field `BYPASSCCODIV2` writer - Bypass feedback clock divide by 2."]
pub type Bypassccodiv2W<'a, REG> = crate::BitWriter<'a, REG, Bypassccodiv2>;
impl<'a, REG> Bypassccodiv2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Divide by 2. The CCO feedback clock is divided by 2 in addition to the programmed M divide."]
    #[inline(always)]
    pub fn divide_by_2(self) -> &'a mut crate::W<REG> {
        self.variant(Bypassccodiv2::DivideBy2)
    }
    #[doc = "Bypass. The CCO feedback clock is divided only by the programmed M divide."]
    #[inline(always)]
    pub fn bypass(self) -> &'a mut crate::W<REG> {
        self.variant(Bypassccodiv2::Bypass)
    }
}
#[doc = "Disable upper frequency limiter.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uplimoff {
    #[doc = "0: Normal mode."]
    Normal = 0,
    #[doc = "1: Upper frequency limiter disabled."]
    Disabled = 1,
}
impl From<Uplimoff> for bool {
    #[inline(always)]
    fn from(variant: Uplimoff) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UPLIMOFF` reader - Disable upper frequency limiter."]
pub type UplimoffR = crate::BitReader<Uplimoff>;
impl UplimoffR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Uplimoff {
        match self.bits {
            false => Uplimoff::Normal,
            true => Uplimoff::Disabled,
        }
    }
    #[doc = "Normal mode."]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == Uplimoff::Normal
    }
    #[doc = "Upper frequency limiter disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Uplimoff::Disabled
    }
}
#[doc = "Field `UPLIMOFF` writer - Disable upper frequency limiter."]
pub type UplimoffW<'a, REG> = crate::BitWriter<'a, REG, Uplimoff>;
impl<'a, REG> UplimoffW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Normal mode."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut crate::W<REG> {
        self.variant(Uplimoff::Normal)
    }
    #[doc = "Upper frequency limiter disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Uplimoff::Disabled)
    }
}
#[doc = "PLL filter control. Set this bit to one when the spread spectrum controller is disabled or at low frequencies. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bandsel {
    #[doc = "0: SSCG control. The PLL filter uses the parameters derived from the spread spectrum controller."]
    SscgControl = 0,
    #[doc = "1: MDEC control. The PLL filter uses the programmable fields SELP, SELR, and SELI in this register to control the filter constants."]
    MdecControl = 1,
}
impl From<Bandsel> for bool {
    #[inline(always)]
    fn from(variant: Bandsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BANDSEL` reader - PLL filter control. Set this bit to one when the spread spectrum controller is disabled or at low frequencies. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1."]
pub type BandselR = crate::BitReader<Bandsel>;
impl BandselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bandsel {
        match self.bits {
            false => Bandsel::SscgControl,
            true => Bandsel::MdecControl,
        }
    }
    #[doc = "SSCG control. The PLL filter uses the parameters derived from the spread spectrum controller."]
    #[inline(always)]
    pub fn is_sscg_control(&self) -> bool {
        *self == Bandsel::SscgControl
    }
    #[doc = "MDEC control. The PLL filter uses the programmable fields SELP, SELR, and SELI in this register to control the filter constants."]
    #[inline(always)]
    pub fn is_mdec_control(&self) -> bool {
        *self == Bandsel::MdecControl
    }
}
#[doc = "Field `BANDSEL` writer - PLL filter control. Set this bit to one when the spread spectrum controller is disabled or at low frequencies. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1."]
pub type BandselW<'a, REG> = crate::BitWriter<'a, REG, Bandsel>;
impl<'a, REG> BandselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "SSCG control. The PLL filter uses the parameters derived from the spread spectrum controller."]
    #[inline(always)]
    pub fn sscg_control(self) -> &'a mut crate::W<REG> {
        self.variant(Bandsel::SscgControl)
    }
    #[doc = "MDEC control. The PLL filter uses the programmable fields SELP, SELR, and SELI in this register to control the filter constants."]
    #[inline(always)]
    pub fn mdec_control(self) -> &'a mut crate::W<REG> {
        self.variant(Bandsel::MdecControl)
    }
}
#[doc = "PLL0 direct input enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Directi {
    #[doc = "0: Disabled. The PLL input divider (N divider) output is used to drive the PLL CCO."]
    Disabled = 0,
    #[doc = "1: Enabled. The PLL input divider (N divider) is bypassed. the PLL input clock is used directly to drive the PLL CCO input."]
    Enabled = 1,
}
impl From<Directi> for bool {
    #[inline(always)]
    fn from(variant: Directi) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIRECTI` reader - PLL0 direct input enable"]
pub type DirectiR = crate::BitReader<Directi>;
impl DirectiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Directi {
        match self.bits {
            false => Directi::Disabled,
            true => Directi::Enabled,
        }
    }
    #[doc = "Disabled. The PLL input divider (N divider) output is used to drive the PLL CCO."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Directi::Disabled
    }
    #[doc = "Enabled. The PLL input divider (N divider) is bypassed. the PLL input clock is used directly to drive the PLL CCO input."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Directi::Enabled
    }
}
#[doc = "Field `DIRECTI` writer - PLL0 direct input enable"]
pub type DirectiW<'a, REG> = crate::BitWriter<'a, REG, Directi>;
impl<'a, REG> DirectiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disabled. The PLL input divider (N divider) output is used to drive the PLL CCO."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Directi::Disabled)
    }
    #[doc = "Enabled. The PLL input divider (N divider) is bypassed. the PLL input clock is used directly to drive the PLL CCO input."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Directi::Enabled)
    }
}
#[doc = "PLL0 direct output enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Directo {
    #[doc = "0: Disabled. The PLL output divider (P divider) is used to create the PLL output."]
    Disabled = 0,
    #[doc = "1: Enabled. The PLL output divider (P divider) is bypassed, the PLL CCO output is used as the PLL output."]
    Enabled = 1,
}
impl From<Directo> for bool {
    #[inline(always)]
    fn from(variant: Directo) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIRECTO` reader - PLL0 direct output enable."]
pub type DirectoR = crate::BitReader<Directo>;
impl DirectoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Directo {
        match self.bits {
            false => Directo::Disabled,
            true => Directo::Enabled,
        }
    }
    #[doc = "Disabled. The PLL output divider (P divider) is used to create the PLL output."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Directo::Disabled
    }
    #[doc = "Enabled. The PLL output divider (P divider) is bypassed, the PLL CCO output is used as the PLL output."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Directo::Enabled
    }
}
#[doc = "Field `DIRECTO` writer - PLL0 direct output enable."]
pub type DirectoW<'a, REG> = crate::BitWriter<'a, REG, Directo>;
impl<'a, REG> DirectoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disabled. The PLL output divider (P divider) is used to create the PLL output."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Directo::Disabled)
    }
    #[doc = "Enabled. The PLL output divider (P divider) is bypassed, the PLL CCO output is used as the PLL output."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Directo::Enabled)
    }
}
impl R {
    #[doc = "Bits 0:3 - Bandwidth select R value"]
    #[inline(always)]
    pub fn selr(&self) -> SelrR {
        SelrR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:9 - Bandwidth select I value."]
    #[inline(always)]
    pub fn seli(&self) -> SeliR {
        SeliR::new(((self.bits >> 4) & 0x3f) as u8)
    }
    #[doc = "Bits 10:14 - Bandwidth select P value"]
    #[inline(always)]
    pub fn selp(&self) -> SelpR {
        SelpR::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bit 15 - PLL bypass control."]
    #[inline(always)]
    pub fn bypass(&self) -> BypassR {
        BypassR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Bypass feedback clock divide by 2."]
    #[inline(always)]
    pub fn bypassccodiv2(&self) -> Bypassccodiv2R {
        Bypassccodiv2R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Disable upper frequency limiter."]
    #[inline(always)]
    pub fn uplimoff(&self) -> UplimoffR {
        UplimoffR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - PLL filter control. Set this bit to one when the spread spectrum controller is disabled or at low frequencies. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1."]
    #[inline(always)]
    pub fn bandsel(&self) -> BandselR {
        BandselR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - PLL0 direct input enable"]
    #[inline(always)]
    pub fn directi(&self) -> DirectiR {
        DirectiR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - PLL0 direct output enable."]
    #[inline(always)]
    pub fn directo(&self) -> DirectoR {
        DirectoR::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - Bandwidth select R value"]
    #[inline(always)]
    pub fn selr(&mut self) -> SelrW<'_, SyspllctrlSpec> {
        SelrW::new(self, 0)
    }
    #[doc = "Bits 4:9 - Bandwidth select I value."]
    #[inline(always)]
    pub fn seli(&mut self) -> SeliW<'_, SyspllctrlSpec> {
        SeliW::new(self, 4)
    }
    #[doc = "Bits 10:14 - Bandwidth select P value"]
    #[inline(always)]
    pub fn selp(&mut self) -> SelpW<'_, SyspllctrlSpec> {
        SelpW::new(self, 10)
    }
    #[doc = "Bit 15 - PLL bypass control."]
    #[inline(always)]
    pub fn bypass(&mut self) -> BypassW<'_, SyspllctrlSpec> {
        BypassW::new(self, 15)
    }
    #[doc = "Bit 16 - Bypass feedback clock divide by 2."]
    #[inline(always)]
    pub fn bypassccodiv2(&mut self) -> Bypassccodiv2W<'_, SyspllctrlSpec> {
        Bypassccodiv2W::new(self, 16)
    }
    #[doc = "Bit 17 - Disable upper frequency limiter."]
    #[inline(always)]
    pub fn uplimoff(&mut self) -> UplimoffW<'_, SyspllctrlSpec> {
        UplimoffW::new(self, 17)
    }
    #[doc = "Bit 18 - PLL filter control. Set this bit to one when the spread spectrum controller is disabled or at low frequencies. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1."]
    #[inline(always)]
    pub fn bandsel(&mut self) -> BandselW<'_, SyspllctrlSpec> {
        BandselW::new(self, 18)
    }
    #[doc = "Bit 19 - PLL0 direct input enable"]
    #[inline(always)]
    pub fn directi(&mut self) -> DirectiW<'_, SyspllctrlSpec> {
        DirectiW::new(self, 19)
    }
    #[doc = "Bit 20 - PLL0 direct output enable."]
    #[inline(always)]
    pub fn directo(&mut self) -> DirectoW<'_, SyspllctrlSpec> {
        DirectoW::new(self, 20)
    }
}
#[doc = "PLL control\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SyspllctrlSpec;
impl crate::RegisterSpec for SyspllctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syspllctrl::R`](R) reader structure"]
impl crate::Readable for SyspllctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`syspllctrl::W`](W) writer structure"]
impl crate::Writable for SyspllctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSPLLCTRL to value 0"]
impl crate::Resettable for SyspllctrlSpec {}
