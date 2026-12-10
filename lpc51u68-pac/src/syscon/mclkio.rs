#[doc = "Register `MCLKIO` reader"]
pub type R = crate::R<MclkioSpec>;
#[doc = "Register `MCLKIO` writer"]
pub type W = crate::W<MclkioSpec>;
#[doc = "MCLK direction control.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    #[doc = "0: The MCLK function is an input."]
    Input = 0,
    #[doc = "1: The MCLK function is an output."]
    Output = 1,
}
impl From<Dir> for bool {
    #[inline(always)]
    fn from(variant: Dir) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIR` reader - MCLK direction control."]
pub type DirR = crate::BitReader<Dir>;
impl DirR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dir {
        match self.bits {
            false => Dir::Input,
            true => Dir::Output,
        }
    }
    #[doc = "The MCLK function is an input."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Dir::Input
    }
    #[doc = "The MCLK function is an output."]
    #[inline(always)]
    pub fn is_output(&self) -> bool {
        *self == Dir::Output
    }
}
#[doc = "Field `DIR` writer - MCLK direction control."]
pub type DirW<'a, REG> = crate::BitWriter<'a, REG, Dir>;
impl<'a, REG> DirW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The MCLK function is an input."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Dir::Input)
    }
    #[doc = "The MCLK function is an output."]
    #[inline(always)]
    pub fn output(self) -> &'a mut crate::W<REG> {
        self.variant(Dir::Output)
    }
}
impl R {
    #[doc = "Bit 0 - MCLK direction control."]
    #[inline(always)]
    pub fn dir(&self) -> DirR {
        DirR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - MCLK direction control."]
    #[inline(always)]
    pub fn dir(&mut self) -> DirW<'_, MclkioSpec> {
        DirW::new(self, 0)
    }
}
#[doc = "MCLK input/output control\n\nYou can [`read`](crate::Reg::read) this register and get [`mclkio::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mclkio::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MclkioSpec;
impl crate::RegisterSpec for MclkioSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mclkio::R`](R) reader structure"]
impl crate::Readable for MclkioSpec {}
#[doc = "`write(|w| ..)` method takes [`mclkio::W`](W) writer structure"]
impl crate::Writable for MclkioSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCLKIO to value 0"]
impl crate::Resettable for MclkioSpec {}
