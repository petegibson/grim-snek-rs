#[doc = "Register `BODCTRL` reader"]
pub type R = crate::R<BodctrlSpec>;
#[doc = "Register `BODCTRL` writer"]
pub type W = crate::W<BodctrlSpec>;
#[doc = "BOD reset level\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bodrstlev {
    #[doc = "0: Level 0: 1.5 V"]
    Level0 = 0,
    #[doc = "1: Level 1: 1.85 V"]
    Level1 = 1,
    #[doc = "2: Level 2: 2.0 V"]
    Level2 = 2,
    #[doc = "3: Level 3: 2.3 V"]
    Level3 = 3,
}
impl From<Bodrstlev> for u8 {
    #[inline(always)]
    fn from(variant: Bodrstlev) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bodrstlev {
    type Ux = u8;
}
impl crate::IsEnum for Bodrstlev {}
#[doc = "Field `BODRSTLEV` reader - BOD reset level"]
pub type BodrstlevR = crate::FieldReader<Bodrstlev>;
impl BodrstlevR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bodrstlev {
        match self.bits {
            0 => Bodrstlev::Level0,
            1 => Bodrstlev::Level1,
            2 => Bodrstlev::Level2,
            3 => Bodrstlev::Level3,
            _ => unreachable!(),
        }
    }
    #[doc = "Level 0: 1.5 V"]
    #[inline(always)]
    pub fn is_level0(&self) -> bool {
        *self == Bodrstlev::Level0
    }
    #[doc = "Level 1: 1.85 V"]
    #[inline(always)]
    pub fn is_level1(&self) -> bool {
        *self == Bodrstlev::Level1
    }
    #[doc = "Level 2: 2.0 V"]
    #[inline(always)]
    pub fn is_level2(&self) -> bool {
        *self == Bodrstlev::Level2
    }
    #[doc = "Level 3: 2.3 V"]
    #[inline(always)]
    pub fn is_level3(&self) -> bool {
        *self == Bodrstlev::Level3
    }
}
#[doc = "Field `BODRSTLEV` writer - BOD reset level"]
pub type BodrstlevW<'a, REG> = crate::FieldWriter<'a, REG, 2, Bodrstlev, crate::Safe>;
impl<'a, REG> BodrstlevW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Level 0: 1.5 V"]
    #[inline(always)]
    pub fn level0(self) -> &'a mut crate::W<REG> {
        self.variant(Bodrstlev::Level0)
    }
    #[doc = "Level 1: 1.85 V"]
    #[inline(always)]
    pub fn level1(self) -> &'a mut crate::W<REG> {
        self.variant(Bodrstlev::Level1)
    }
    #[doc = "Level 2: 2.0 V"]
    #[inline(always)]
    pub fn level2(self) -> &'a mut crate::W<REG> {
        self.variant(Bodrstlev::Level2)
    }
    #[doc = "Level 3: 2.3 V"]
    #[inline(always)]
    pub fn level3(self) -> &'a mut crate::W<REG> {
        self.variant(Bodrstlev::Level3)
    }
}
#[doc = "BOD reset enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bodrstena {
    #[doc = "0: Disable reset function."]
    Disable = 0,
    #[doc = "1: Enable reset function."]
    Enable = 1,
}
impl From<Bodrstena> for bool {
    #[inline(always)]
    fn from(variant: Bodrstena) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BODRSTENA` reader - BOD reset enable"]
pub type BodrstenaR = crate::BitReader<Bodrstena>;
impl BodrstenaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bodrstena {
        match self.bits {
            false => Bodrstena::Disable,
            true => Bodrstena::Enable,
        }
    }
    #[doc = "Disable reset function."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Bodrstena::Disable
    }
    #[doc = "Enable reset function."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Bodrstena::Enable
    }
}
#[doc = "Field `BODRSTENA` writer - BOD reset enable"]
pub type BodrstenaW<'a, REG> = crate::BitWriter<'a, REG, Bodrstena>;
impl<'a, REG> BodrstenaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disable reset function."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Bodrstena::Disable)
    }
    #[doc = "Enable reset function."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Bodrstena::Enable)
    }
}
#[doc = "BOD interrupt level\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bodintlev {
    #[doc = "0: Level 0: 2.05 V"]
    Level0 = 0,
    #[doc = "1: Level 1: 2.45 V"]
    Level1 = 1,
    #[doc = "2: Level 2: 2.75 V"]
    Level2 = 2,
    #[doc = "3: Level 3: 3.05 V"]
    Level3 = 3,
}
impl From<Bodintlev> for u8 {
    #[inline(always)]
    fn from(variant: Bodintlev) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bodintlev {
    type Ux = u8;
}
impl crate::IsEnum for Bodintlev {}
#[doc = "Field `BODINTLEV` reader - BOD interrupt level"]
pub type BodintlevR = crate::FieldReader<Bodintlev>;
impl BodintlevR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bodintlev {
        match self.bits {
            0 => Bodintlev::Level0,
            1 => Bodintlev::Level1,
            2 => Bodintlev::Level2,
            3 => Bodintlev::Level3,
            _ => unreachable!(),
        }
    }
    #[doc = "Level 0: 2.05 V"]
    #[inline(always)]
    pub fn is_level0(&self) -> bool {
        *self == Bodintlev::Level0
    }
    #[doc = "Level 1: 2.45 V"]
    #[inline(always)]
    pub fn is_level1(&self) -> bool {
        *self == Bodintlev::Level1
    }
    #[doc = "Level 2: 2.75 V"]
    #[inline(always)]
    pub fn is_level2(&self) -> bool {
        *self == Bodintlev::Level2
    }
    #[doc = "Level 3: 3.05 V"]
    #[inline(always)]
    pub fn is_level3(&self) -> bool {
        *self == Bodintlev::Level3
    }
}
#[doc = "Field `BODINTLEV` writer - BOD interrupt level"]
pub type BodintlevW<'a, REG> = crate::FieldWriter<'a, REG, 2, Bodintlev, crate::Safe>;
impl<'a, REG> BodintlevW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Level 0: 2.05 V"]
    #[inline(always)]
    pub fn level0(self) -> &'a mut crate::W<REG> {
        self.variant(Bodintlev::Level0)
    }
    #[doc = "Level 1: 2.45 V"]
    #[inline(always)]
    pub fn level1(self) -> &'a mut crate::W<REG> {
        self.variant(Bodintlev::Level1)
    }
    #[doc = "Level 2: 2.75 V"]
    #[inline(always)]
    pub fn level2(self) -> &'a mut crate::W<REG> {
        self.variant(Bodintlev::Level2)
    }
    #[doc = "Level 3: 3.05 V"]
    #[inline(always)]
    pub fn level3(self) -> &'a mut crate::W<REG> {
        self.variant(Bodintlev::Level3)
    }
}
#[doc = "BOD interrupt enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bodintena {
    #[doc = "0: Disable interrupt function."]
    Disable = 0,
    #[doc = "1: Enable interrupt function."]
    Enable = 1,
}
impl From<Bodintena> for bool {
    #[inline(always)]
    fn from(variant: Bodintena) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BODINTENA` reader - BOD interrupt enable"]
pub type BodintenaR = crate::BitReader<Bodintena>;
impl BodintenaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bodintena {
        match self.bits {
            false => Bodintena::Disable,
            true => Bodintena::Enable,
        }
    }
    #[doc = "Disable interrupt function."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Bodintena::Disable
    }
    #[doc = "Enable interrupt function."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Bodintena::Enable
    }
}
#[doc = "Field `BODINTENA` writer - BOD interrupt enable"]
pub type BodintenaW<'a, REG> = crate::BitWriter<'a, REG, Bodintena>;
impl<'a, REG> BodintenaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disable interrupt function."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Bodintena::Disable)
    }
    #[doc = "Enable interrupt function."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Bodintena::Enable)
    }
}
#[doc = "Field `BODRSTSTAT` reader - BOD reset status. When 1, a BOD reset has occurred. Cleared by writing 1 to this bit."]
pub type BodrststatR = crate::BitReader;
#[doc = "Field `BODRSTSTAT` writer - BOD reset status. When 1, a BOD reset has occurred. Cleared by writing 1 to this bit."]
pub type BodrststatW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BODINTSTAT` reader - BOD interrupt status. When 1, a BOD interrupt has occurred. Cleared by writing 1 to this bit."]
pub type BodintstatR = crate::BitReader;
#[doc = "Field `BODINTSTAT` writer - BOD interrupt status. When 1, a BOD interrupt has occurred. Cleared by writing 1 to this bit."]
pub type BodintstatW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1 - BOD reset level"]
    #[inline(always)]
    pub fn bodrstlev(&self) -> BodrstlevR {
        BodrstlevR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - BOD reset enable"]
    #[inline(always)]
    pub fn bodrstena(&self) -> BodrstenaR {
        BodrstenaR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - BOD interrupt level"]
    #[inline(always)]
    pub fn bodintlev(&self) -> BodintlevR {
        BodintlevR::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - BOD interrupt enable"]
    #[inline(always)]
    pub fn bodintena(&self) -> BodintenaR {
        BodintenaR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - BOD reset status. When 1, a BOD reset has occurred. Cleared by writing 1 to this bit."]
    #[inline(always)]
    pub fn bodrststat(&self) -> BodrststatR {
        BodrststatR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - BOD interrupt status. When 1, a BOD interrupt has occurred. Cleared by writing 1 to this bit."]
    #[inline(always)]
    pub fn bodintstat(&self) -> BodintstatR {
        BodintstatR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - BOD reset level"]
    #[inline(always)]
    pub fn bodrstlev(&mut self) -> BodrstlevW<'_, BodctrlSpec> {
        BodrstlevW::new(self, 0)
    }
    #[doc = "Bit 2 - BOD reset enable"]
    #[inline(always)]
    pub fn bodrstena(&mut self) -> BodrstenaW<'_, BodctrlSpec> {
        BodrstenaW::new(self, 2)
    }
    #[doc = "Bits 3:4 - BOD interrupt level"]
    #[inline(always)]
    pub fn bodintlev(&mut self) -> BodintlevW<'_, BodctrlSpec> {
        BodintlevW::new(self, 3)
    }
    #[doc = "Bit 5 - BOD interrupt enable"]
    #[inline(always)]
    pub fn bodintena(&mut self) -> BodintenaW<'_, BodctrlSpec> {
        BodintenaW::new(self, 5)
    }
    #[doc = "Bit 6 - BOD reset status. When 1, a BOD reset has occurred. Cleared by writing 1 to this bit."]
    #[inline(always)]
    pub fn bodrststat(&mut self) -> BodrststatW<'_, BodctrlSpec> {
        BodrststatW::new(self, 6)
    }
    #[doc = "Bit 7 - BOD interrupt status. When 1, a BOD interrupt has occurred. Cleared by writing 1 to this bit."]
    #[inline(always)]
    pub fn bodintstat(&mut self) -> BodintstatW<'_, BodctrlSpec> {
        BodintstatW::new(self, 7)
    }
}
#[doc = "Brown-Out Detect control\n\nYou can [`read`](crate::Reg::read) this register and get [`bodctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bodctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BodctrlSpec;
impl crate::RegisterSpec for BodctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bodctrl::R`](R) reader structure"]
impl crate::Readable for BodctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`bodctrl::W`](W) writer structure"]
impl crate::Writable for BodctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BODCTRL to value 0"]
impl crate::Resettable for BodctrlSpec {}
