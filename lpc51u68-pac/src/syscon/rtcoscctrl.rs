#[doc = "Register `RTCOSCCTRL` reader"]
pub type R = crate::R<RtcoscctrlSpec>;
#[doc = "Register `RTCOSCCTRL` writer"]
pub type W = crate::W<RtcoscctrlSpec>;
#[doc = "RTC 32 kHz clock enable.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En {
    #[doc = "0: Disabled. RTC clock off."]
    Disabled = 0,
    #[doc = "1: Enabled. RTC clock on."]
    Enabled = 1,
}
impl From<En> for bool {
    #[inline(always)]
    fn from(variant: En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN` reader - RTC 32 kHz clock enable."]
pub type EnR = crate::BitReader<En>;
impl EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En {
        match self.bits {
            false => En::Disabled,
            true => En::Enabled,
        }
    }
    #[doc = "Disabled. RTC clock off."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == En::Disabled
    }
    #[doc = "Enabled. RTC clock on."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == En::Enabled
    }
}
#[doc = "Field `EN` writer - RTC 32 kHz clock enable."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG, En>;
impl<'a, REG> EnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disabled. RTC clock off."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(En::Disabled)
    }
    #[doc = "Enabled. RTC clock on."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(En::Enabled)
    }
}
impl R {
    #[doc = "Bit 0 - RTC 32 kHz clock enable."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - RTC 32 kHz clock enable."]
    #[inline(always)]
    pub fn en(&mut self) -> EnW<'_, RtcoscctrlSpec> {
        EnW::new(self, 0)
    }
}
#[doc = "RTC oscillator 32 kHz output control\n\nYou can [`read`](crate::Reg::read) this register and get [`rtcoscctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtcoscctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RtcoscctrlSpec;
impl crate::RegisterSpec for RtcoscctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtcoscctrl::R`](R) reader structure"]
impl crate::Readable for RtcoscctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`rtcoscctrl::W`](W) writer structure"]
impl crate::Writable for RtcoscctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RTCOSCCTRL to value 0x01"]
impl crate::Resettable for RtcoscctrlSpec {
    const RESET_VALUE: u32 = 0x01;
}
