#[doc = "Register `ICSR` reader"]
pub type R = crate::R<IcsrSpec>;
#[doc = "Register `ICSR` writer"]
pub type W = crate::W<IcsrSpec>;
#[doc = "Field `VECTACTIVE` reader - Active exception number"]
pub type VectactiveR = crate::FieldReader<u16>;
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rettobase {
    #[doc = "0: there are preempted active exceptions to execute"]
    Rettobase0 = 0,
    #[doc = "1: there are no active exceptions, or the currently-executing exception is the only active exception"]
    Rettobase1 = 1,
}
impl From<Rettobase> for bool {
    #[inline(always)]
    fn from(variant: Rettobase) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RETTOBASE` reader - no description available"]
pub type RettobaseR = crate::BitReader<Rettobase>;
impl RettobaseR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rettobase {
        match self.bits {
            false => Rettobase::Rettobase0,
            true => Rettobase::Rettobase1,
        }
    }
    #[doc = "there are preempted active exceptions to execute"]
    #[inline(always)]
    pub fn is_rettobase_0(&self) -> bool {
        *self == Rettobase::Rettobase0
    }
    #[doc = "there are no active exceptions, or the currently-executing exception is the only active exception"]
    #[inline(always)]
    pub fn is_rettobase_1(&self) -> bool {
        *self == Rettobase::Rettobase1
    }
}
#[doc = "Field `VECTPENDING` reader - Exception number of the highest priority pending enabled exception"]
pub type VectpendingR = crate::FieldReader;
#[doc = "Field `ISRPENDING` reader - no description available"]
pub type IsrpendingR = crate::BitReader;
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Isrpreempt {
    #[doc = "0: Will not service"]
    Isrpreempt0 = 0,
    #[doc = "1: Will service a pending exception"]
    Isrpreempt1 = 1,
}
impl From<Isrpreempt> for bool {
    #[inline(always)]
    fn from(variant: Isrpreempt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ISRPREEMPT` reader - no description available"]
pub type IsrpreemptR = crate::BitReader<Isrpreempt>;
impl IsrpreemptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Isrpreempt {
        match self.bits {
            false => Isrpreempt::Isrpreempt0,
            true => Isrpreempt::Isrpreempt1,
        }
    }
    #[doc = "Will not service"]
    #[inline(always)]
    pub fn is_isrpreempt_0(&self) -> bool {
        *self == Isrpreempt::Isrpreempt0
    }
    #[doc = "Will service a pending exception"]
    #[inline(always)]
    pub fn is_isrpreempt_1(&self) -> bool {
        *self == Isrpreempt::Isrpreempt1
    }
}
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pendstclr {
    #[doc = "0: no effect"]
    Pendstclr0 = 0,
    #[doc = "1: removes the pending state from the SysTick exception"]
    Pendstclr1 = 1,
}
impl From<Pendstclr> for bool {
    #[inline(always)]
    fn from(variant: Pendstclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PENDSTCLR` writer - no description available"]
pub type PendstclrW<'a, REG> = crate::BitWriter<'a, REG, Pendstclr>;
impl<'a, REG> PendstclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "no effect"]
    #[inline(always)]
    pub fn pendstclr_0(self) -> &'a mut crate::W<REG> {
        self.variant(Pendstclr::Pendstclr0)
    }
    #[doc = "removes the pending state from the SysTick exception"]
    #[inline(always)]
    pub fn pendstclr_1(self) -> &'a mut crate::W<REG> {
        self.variant(Pendstclr::Pendstclr1)
    }
}
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pendstset {
    #[doc = "0: write: no effect; read: SysTick exception is not pending"]
    Pendstset0 = 0,
    #[doc = "1: write: changes SysTick exception state to pending; read: SysTick exception is pending"]
    Pendstset1 = 1,
}
impl From<Pendstset> for bool {
    #[inline(always)]
    fn from(variant: Pendstset) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PENDSTSET` reader - no description available"]
pub type PendstsetR = crate::BitReader<Pendstset>;
impl PendstsetR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pendstset {
        match self.bits {
            false => Pendstset::Pendstset0,
            true => Pendstset::Pendstset1,
        }
    }
    #[doc = "write: no effect; read: SysTick exception is not pending"]
    #[inline(always)]
    pub fn is_pendstset_0(&self) -> bool {
        *self == Pendstset::Pendstset0
    }
    #[doc = "write: changes SysTick exception state to pending; read: SysTick exception is pending"]
    #[inline(always)]
    pub fn is_pendstset_1(&self) -> bool {
        *self == Pendstset::Pendstset1
    }
}
#[doc = "Field `PENDSTSET` writer - no description available"]
pub type PendstsetW<'a, REG> = crate::BitWriter<'a, REG, Pendstset>;
impl<'a, REG> PendstsetW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "write: no effect; read: SysTick exception is not pending"]
    #[inline(always)]
    pub fn pendstset_0(self) -> &'a mut crate::W<REG> {
        self.variant(Pendstset::Pendstset0)
    }
    #[doc = "write: changes SysTick exception state to pending; read: SysTick exception is pending"]
    #[inline(always)]
    pub fn pendstset_1(self) -> &'a mut crate::W<REG> {
        self.variant(Pendstset::Pendstset1)
    }
}
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pendsvclr {
    #[doc = "0: no effect"]
    Pendsvclr0 = 0,
    #[doc = "1: removes the pending state from the PendSV exception"]
    Pendsvclr1 = 1,
}
impl From<Pendsvclr> for bool {
    #[inline(always)]
    fn from(variant: Pendsvclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PENDSVCLR` writer - no description available"]
pub type PendsvclrW<'a, REG> = crate::BitWriter<'a, REG, Pendsvclr>;
impl<'a, REG> PendsvclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "no effect"]
    #[inline(always)]
    pub fn pendsvclr_0(self) -> &'a mut crate::W<REG> {
        self.variant(Pendsvclr::Pendsvclr0)
    }
    #[doc = "removes the pending state from the PendSV exception"]
    #[inline(always)]
    pub fn pendsvclr_1(self) -> &'a mut crate::W<REG> {
        self.variant(Pendsvclr::Pendsvclr1)
    }
}
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pendsvset {
    #[doc = "0: write: no effect; read: PendSV exception is not pending"]
    Pendsvset0 = 0,
    #[doc = "1: write: changes PendSV exception state to pending; read: PendSV exception is pending"]
    Pendsvset1 = 1,
}
impl From<Pendsvset> for bool {
    #[inline(always)]
    fn from(variant: Pendsvset) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PENDSVSET` reader - no description available"]
pub type PendsvsetR = crate::BitReader<Pendsvset>;
impl PendsvsetR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pendsvset {
        match self.bits {
            false => Pendsvset::Pendsvset0,
            true => Pendsvset::Pendsvset1,
        }
    }
    #[doc = "write: no effect; read: PendSV exception is not pending"]
    #[inline(always)]
    pub fn is_pendsvset_0(&self) -> bool {
        *self == Pendsvset::Pendsvset0
    }
    #[doc = "write: changes PendSV exception state to pending; read: PendSV exception is pending"]
    #[inline(always)]
    pub fn is_pendsvset_1(&self) -> bool {
        *self == Pendsvset::Pendsvset1
    }
}
#[doc = "Field `PENDSVSET` writer - no description available"]
pub type PendsvsetW<'a, REG> = crate::BitWriter<'a, REG, Pendsvset>;
impl<'a, REG> PendsvsetW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "write: no effect; read: PendSV exception is not pending"]
    #[inline(always)]
    pub fn pendsvset_0(self) -> &'a mut crate::W<REG> {
        self.variant(Pendsvset::Pendsvset0)
    }
    #[doc = "write: changes PendSV exception state to pending; read: PendSV exception is pending"]
    #[inline(always)]
    pub fn pendsvset_1(self) -> &'a mut crate::W<REG> {
        self.variant(Pendsvset::Pendsvset1)
    }
}
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nmipendset {
    #[doc = "0: write: no effect; read: NMI exception is not pending"]
    Nmipendset0 = 0,
    #[doc = "1: write: changes NMI exception state to pending; read: NMI exception is pending"]
    Nmipendset1 = 1,
}
impl From<Nmipendset> for bool {
    #[inline(always)]
    fn from(variant: Nmipendset) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `NMIPENDSET` reader - no description available"]
pub type NmipendsetR = crate::BitReader<Nmipendset>;
impl NmipendsetR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Nmipendset {
        match self.bits {
            false => Nmipendset::Nmipendset0,
            true => Nmipendset::Nmipendset1,
        }
    }
    #[doc = "write: no effect; read: NMI exception is not pending"]
    #[inline(always)]
    pub fn is_nmipendset_0(&self) -> bool {
        *self == Nmipendset::Nmipendset0
    }
    #[doc = "write: changes NMI exception state to pending; read: NMI exception is pending"]
    #[inline(always)]
    pub fn is_nmipendset_1(&self) -> bool {
        *self == Nmipendset::Nmipendset1
    }
}
#[doc = "Field `NMIPENDSET` writer - no description available"]
pub type NmipendsetW<'a, REG> = crate::BitWriter<'a, REG, Nmipendset>;
impl<'a, REG> NmipendsetW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "write: no effect; read: NMI exception is not pending"]
    #[inline(always)]
    pub fn nmipendset_0(self) -> &'a mut crate::W<REG> {
        self.variant(Nmipendset::Nmipendset0)
    }
    #[doc = "write: changes NMI exception state to pending; read: NMI exception is pending"]
    #[inline(always)]
    pub fn nmipendset_1(self) -> &'a mut crate::W<REG> {
        self.variant(Nmipendset::Nmipendset1)
    }
}
impl R {
    #[doc = "Bits 0:8 - Active exception number"]
    #[inline(always)]
    pub fn vectactive(&self) -> VectactiveR {
        VectactiveR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 11 - no description available"]
    #[inline(always)]
    pub fn rettobase(&self) -> RettobaseR {
        RettobaseR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:17 - Exception number of the highest priority pending enabled exception"]
    #[inline(always)]
    pub fn vectpending(&self) -> VectpendingR {
        VectpendingR::new(((self.bits >> 12) & 0x3f) as u8)
    }
    #[doc = "Bit 22 - no description available"]
    #[inline(always)]
    pub fn isrpending(&self) -> IsrpendingR {
        IsrpendingR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - no description available"]
    #[inline(always)]
    pub fn isrpreempt(&self) -> IsrpreemptR {
        IsrpreemptR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 26 - no description available"]
    #[inline(always)]
    pub fn pendstset(&self) -> PendstsetR {
        PendstsetR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - no description available"]
    #[inline(always)]
    pub fn pendsvset(&self) -> PendsvsetR {
        PendsvsetR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 31 - no description available"]
    #[inline(always)]
    pub fn nmipendset(&self) -> NmipendsetR {
        NmipendsetR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 25 - no description available"]
    #[inline(always)]
    pub fn pendstclr(&mut self) -> PendstclrW<'_, IcsrSpec> {
        PendstclrW::new(self, 25)
    }
    #[doc = "Bit 26 - no description available"]
    #[inline(always)]
    pub fn pendstset(&mut self) -> PendstsetW<'_, IcsrSpec> {
        PendstsetW::new(self, 26)
    }
    #[doc = "Bit 27 - no description available"]
    #[inline(always)]
    pub fn pendsvclr(&mut self) -> PendsvclrW<'_, IcsrSpec> {
        PendsvclrW::new(self, 27)
    }
    #[doc = "Bit 28 - no description available"]
    #[inline(always)]
    pub fn pendsvset(&mut self) -> PendsvsetW<'_, IcsrSpec> {
        PendsvsetW::new(self, 28)
    }
    #[doc = "Bit 31 - no description available"]
    #[inline(always)]
    pub fn nmipendset(&mut self) -> NmipendsetW<'_, IcsrSpec> {
        NmipendsetW::new(self, 31)
    }
}
#[doc = "Interrupt Control and State Register\n\nYou can [`read`](crate::Reg::read) this register and get [`icsr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icsr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcsrSpec;
impl crate::RegisterSpec for IcsrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icsr::R`](R) reader structure"]
impl crate::Readable for IcsrSpec {}
#[doc = "`write(|w| ..)` method takes [`icsr::W`](W) writer structure"]
impl crate::Writable for IcsrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICSR to value 0"]
impl crate::Resettable for IcsrSpec {}
