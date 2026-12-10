#[doc = "Register `ASYNCAPBCTRL` reader"]
pub type R = crate::R<AsyncapbctrlSpec>;
#[doc = "Register `ASYNCAPBCTRL` writer"]
pub type W = crate::W<AsyncapbctrlSpec>;
#[doc = "Enables the asynchronous APB bridge and subsystem.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enable {
    #[doc = "0: Disabled. Asynchronous APB bridge is disabled."]
    Disabled = 0,
    #[doc = "1: Enabled. Asynchronous APB bridge is enabled."]
    Enabled = 1,
}
impl From<Enable> for bool {
    #[inline(always)]
    fn from(variant: Enable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ENABLE` reader - Enables the asynchronous APB bridge and subsystem."]
pub type EnableR = crate::BitReader<Enable>;
impl EnableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Enable {
        match self.bits {
            false => Enable::Disabled,
            true => Enable::Enabled,
        }
    }
    #[doc = "Disabled. Asynchronous APB bridge is disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Enable::Disabled
    }
    #[doc = "Enabled. Asynchronous APB bridge is enabled."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Enable::Enabled
    }
}
#[doc = "Field `ENABLE` writer - Enables the asynchronous APB bridge and subsystem."]
pub type EnableW<'a, REG> = crate::BitWriter<'a, REG, Enable>;
impl<'a, REG> EnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disabled. Asynchronous APB bridge is disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Enable::Disabled)
    }
    #[doc = "Enabled. Asynchronous APB bridge is enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Enable::Enabled)
    }
}
impl R {
    #[doc = "Bit 0 - Enables the asynchronous APB bridge and subsystem."]
    #[inline(always)]
    pub fn enable(&self) -> EnableR {
        EnableR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enables the asynchronous APB bridge and subsystem."]
    #[inline(always)]
    pub fn enable(&mut self) -> EnableW<'_, AsyncapbctrlSpec> {
        EnableW::new(self, 0)
    }
}
#[doc = "Asynchronous APB Control\n\nYou can [`read`](crate::Reg::read) this register and get [`asyncapbctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AsyncapbctrlSpec;
impl crate::RegisterSpec for AsyncapbctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`asyncapbctrl::R`](R) reader structure"]
impl crate::Readable for AsyncapbctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`asyncapbctrl::W`](W) writer structure"]
impl crate::Writable for AsyncapbctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ASYNCAPBCTRL to value 0x01"]
impl crate::Resettable for AsyncapbctrlSpec {
    const RESET_VALUE: u32 = 0x01;
}
