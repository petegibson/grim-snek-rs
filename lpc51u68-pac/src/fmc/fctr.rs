#[doc = "Register `FCTR` reader"]
pub type R = crate::R<FctrSpec>;
#[doc = "Register `FCTR` writer"]
pub type W = crate::W<FctrSpec>;
#[doc = "Field `FS_RD0` reader - Value must be 0 for signature generation."]
pub type FsRd0R = crate::BitReader;
#[doc = "Field `FS_RD0` writer - Value must be 0 for signature generation."]
pub type FsRd0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FS_RD1` reader - Value must be 1 for signature generation."]
pub type FsRd1R = crate::BitReader;
#[doc = "Field `FS_RD1` writer - Value must be 1 for signature generation."]
pub type FsRd1W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 3 - Value must be 0 for signature generation."]
    #[inline(always)]
    pub fn fs_rd0(&self) -> FsRd0R {
        FsRd0R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Value must be 1 for signature generation."]
    #[inline(always)]
    pub fn fs_rd1(&self) -> FsRd1R {
        FsRd1R::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 3 - Value must be 0 for signature generation."]
    #[inline(always)]
    pub fn fs_rd0(&mut self) -> FsRd0W<'_, FctrSpec> {
        FsRd0W::new(self, 3)
    }
    #[doc = "Bit 4 - Value must be 1 for signature generation."]
    #[inline(always)]
    pub fn fs_rd1(&mut self) -> FsRd1W<'_, FctrSpec> {
        FsRd1W::new(self, 4)
    }
}
#[doc = "Control register\n\nYou can [`read`](crate::Reg::read) this register and get [`fctr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fctr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FctrSpec;
impl crate::RegisterSpec for FctrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fctr::R`](R) reader structure"]
impl crate::Readable for FctrSpec {}
#[doc = "`write(|w| ..)` method takes [`fctr::W`](W) writer structure"]
impl crate::Writable for FctrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FCTR to value 0x0020_0005"]
impl crate::Resettable for FctrSpec {
    const RESET_VALUE: u32 = 0x0020_0005;
}
