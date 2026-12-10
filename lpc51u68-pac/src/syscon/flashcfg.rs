#[doc = "Register `FLASHCFG` reader"]
pub type R = crate::R<FlashcfgSpec>;
#[doc = "Register `FLASHCFG` writer"]
pub type W = crate::W<FlashcfgSpec>;
#[doc = "Instruction fetch configuration. This field determines how flash accelerator buffers are used for instruction fetches.\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fetchcfg {
    #[doc = "0: Instruction fetches from flash are not buffered. Every fetch request from the CPU results in a read of the flash memory. This setting may use significantly more power than when buffering is enabled."]
    NoBuffer = 0,
    #[doc = "1: One buffer is used for all instruction fetches."]
    OneBuffer = 1,
    #[doc = "2: All buffers may be used for instruction fetches."]
    AllBuffers = 2,
}
impl From<Fetchcfg> for u8 {
    #[inline(always)]
    fn from(variant: Fetchcfg) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fetchcfg {
    type Ux = u8;
}
impl crate::IsEnum for Fetchcfg {}
#[doc = "Field `FETCHCFG` reader - Instruction fetch configuration. This field determines how flash accelerator buffers are used for instruction fetches."]
pub type FetchcfgR = crate::FieldReader<Fetchcfg>;
impl FetchcfgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fetchcfg> {
        match self.bits {
            0 => Some(Fetchcfg::NoBuffer),
            1 => Some(Fetchcfg::OneBuffer),
            2 => Some(Fetchcfg::AllBuffers),
            _ => None,
        }
    }
    #[doc = "Instruction fetches from flash are not buffered. Every fetch request from the CPU results in a read of the flash memory. This setting may use significantly more power than when buffering is enabled."]
    #[inline(always)]
    pub fn is_no_buffer(&self) -> bool {
        *self == Fetchcfg::NoBuffer
    }
    #[doc = "One buffer is used for all instruction fetches."]
    #[inline(always)]
    pub fn is_one_buffer(&self) -> bool {
        *self == Fetchcfg::OneBuffer
    }
    #[doc = "All buffers may be used for instruction fetches."]
    #[inline(always)]
    pub fn is_all_buffers(&self) -> bool {
        *self == Fetchcfg::AllBuffers
    }
}
#[doc = "Field `FETCHCFG` writer - Instruction fetch configuration. This field determines how flash accelerator buffers are used for instruction fetches."]
pub type FetchcfgW<'a, REG> = crate::FieldWriter<'a, REG, 2, Fetchcfg>;
impl<'a, REG> FetchcfgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Instruction fetches from flash are not buffered. Every fetch request from the CPU results in a read of the flash memory. This setting may use significantly more power than when buffering is enabled."]
    #[inline(always)]
    pub fn no_buffer(self) -> &'a mut crate::W<REG> {
        self.variant(Fetchcfg::NoBuffer)
    }
    #[doc = "One buffer is used for all instruction fetches."]
    #[inline(always)]
    pub fn one_buffer(self) -> &'a mut crate::W<REG> {
        self.variant(Fetchcfg::OneBuffer)
    }
    #[doc = "All buffers may be used for instruction fetches."]
    #[inline(always)]
    pub fn all_buffers(self) -> &'a mut crate::W<REG> {
        self.variant(Fetchcfg::AllBuffers)
    }
}
#[doc = "Data read configuration. This field determines how flash accelerator buffers are used for data accesses.\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Datacfg {
    #[doc = "0: Data accesses from flash are not buffered. Every data access from the CPU results in a read of the flash memory."]
    NotBuffered = 0,
    #[doc = "1: One buffer is used for all data accesses."]
    OneBuffer = 1,
    #[doc = "2: All buffers may be used for data accesses."]
    AllBuffers = 2,
}
impl From<Datacfg> for u8 {
    #[inline(always)]
    fn from(variant: Datacfg) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Datacfg {
    type Ux = u8;
}
impl crate::IsEnum for Datacfg {}
#[doc = "Field `DATACFG` reader - Data read configuration. This field determines how flash accelerator buffers are used for data accesses."]
pub type DatacfgR = crate::FieldReader<Datacfg>;
impl DatacfgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Datacfg> {
        match self.bits {
            0 => Some(Datacfg::NotBuffered),
            1 => Some(Datacfg::OneBuffer),
            2 => Some(Datacfg::AllBuffers),
            _ => None,
        }
    }
    #[doc = "Data accesses from flash are not buffered. Every data access from the CPU results in a read of the flash memory."]
    #[inline(always)]
    pub fn is_not_buffered(&self) -> bool {
        *self == Datacfg::NotBuffered
    }
    #[doc = "One buffer is used for all data accesses."]
    #[inline(always)]
    pub fn is_one_buffer(&self) -> bool {
        *self == Datacfg::OneBuffer
    }
    #[doc = "All buffers may be used for data accesses."]
    #[inline(always)]
    pub fn is_all_buffers(&self) -> bool {
        *self == Datacfg::AllBuffers
    }
}
#[doc = "Field `DATACFG` writer - Data read configuration. This field determines how flash accelerator buffers are used for data accesses."]
pub type DatacfgW<'a, REG> = crate::FieldWriter<'a, REG, 2, Datacfg>;
impl<'a, REG> DatacfgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Data accesses from flash are not buffered. Every data access from the CPU results in a read of the flash memory."]
    #[inline(always)]
    pub fn not_buffered(self) -> &'a mut crate::W<REG> {
        self.variant(Datacfg::NotBuffered)
    }
    #[doc = "One buffer is used for all data accesses."]
    #[inline(always)]
    pub fn one_buffer(self) -> &'a mut crate::W<REG> {
        self.variant(Datacfg::OneBuffer)
    }
    #[doc = "All buffers may be used for data accesses."]
    #[inline(always)]
    pub fn all_buffers(self) -> &'a mut crate::W<REG> {
        self.variant(Datacfg::AllBuffers)
    }
}
#[doc = "Acceleration enable.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accel {
    #[doc = "0: Flash acceleration is disabled. Every flash read (including those fulfilled from a buffer) takes FLASHTIM + 1 system clocks. This allows more determinism at a cost of performance."]
    Disabled = 0,
    #[doc = "1: Flash acceleration is enabled. Performance is enhanced, dependent on other FLASHCFG settings."]
    Enabled = 1,
}
impl From<Accel> for bool {
    #[inline(always)]
    fn from(variant: Accel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCEL` reader - Acceleration enable."]
pub type AccelR = crate::BitReader<Accel>;
impl AccelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accel {
        match self.bits {
            false => Accel::Disabled,
            true => Accel::Enabled,
        }
    }
    #[doc = "Flash acceleration is disabled. Every flash read (including those fulfilled from a buffer) takes FLASHTIM + 1 system clocks. This allows more determinism at a cost of performance."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Accel::Disabled
    }
    #[doc = "Flash acceleration is enabled. Performance is enhanced, dependent on other FLASHCFG settings."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Accel::Enabled
    }
}
#[doc = "Field `ACCEL` writer - Acceleration enable."]
pub type AccelW<'a, REG> = crate::BitWriter<'a, REG, Accel>;
impl<'a, REG> AccelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Flash acceleration is disabled. Every flash read (including those fulfilled from a buffer) takes FLASHTIM + 1 system clocks. This allows more determinism at a cost of performance."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Accel::Disabled)
    }
    #[doc = "Flash acceleration is enabled. Performance is enhanced, dependent on other FLASHCFG settings."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Accel::Enabled)
    }
}
#[doc = "Prefetch enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefen {
    #[doc = "0: No instruction prefetch is performed."]
    NoPrefetch = 0,
    #[doc = "1: If the FETCHCFG field is not 0, the next flash line following the current execution address is automatically prefetched if it is not already buffered."]
    Prefetch = 1,
}
impl From<Prefen> for bool {
    #[inline(always)]
    fn from(variant: Prefen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PREFEN` reader - Prefetch enable."]
pub type PrefenR = crate::BitReader<Prefen>;
impl PrefenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Prefen {
        match self.bits {
            false => Prefen::NoPrefetch,
            true => Prefen::Prefetch,
        }
    }
    #[doc = "No instruction prefetch is performed."]
    #[inline(always)]
    pub fn is_no_prefetch(&self) -> bool {
        *self == Prefen::NoPrefetch
    }
    #[doc = "If the FETCHCFG field is not 0, the next flash line following the current execution address is automatically prefetched if it is not already buffered."]
    #[inline(always)]
    pub fn is_prefetch(&self) -> bool {
        *self == Prefen::Prefetch
    }
}
#[doc = "Field `PREFEN` writer - Prefetch enable."]
pub type PrefenW<'a, REG> = crate::BitWriter<'a, REG, Prefen>;
impl<'a, REG> PrefenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "No instruction prefetch is performed."]
    #[inline(always)]
    pub fn no_prefetch(self) -> &'a mut crate::W<REG> {
        self.variant(Prefen::NoPrefetch)
    }
    #[doc = "If the FETCHCFG field is not 0, the next flash line following the current execution address is automatically prefetched if it is not already buffered."]
    #[inline(always)]
    pub fn prefetch(self) -> &'a mut crate::W<REG> {
        self.variant(Prefen::Prefetch)
    }
}
#[doc = "Prefetch override. This bit only applies when PREFEN = 1 and a buffered instruction is completing for which the next flash line is not already buffered or being prefetched.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefovr {
    #[doc = "0: Any previously initiated prefetch will be completed."]
    PrefetchCompleted = 0,
    #[doc = "1: Any previously initiated prefetch will be aborted, and the next flash line following the current execution address will be prefetched if not already buffered."]
    PrefetchAbort = 1,
}
impl From<Prefovr> for bool {
    #[inline(always)]
    fn from(variant: Prefovr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PREFOVR` reader - Prefetch override. This bit only applies when PREFEN = 1 and a buffered instruction is completing for which the next flash line is not already buffered or being prefetched."]
pub type PrefovrR = crate::BitReader<Prefovr>;
impl PrefovrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Prefovr {
        match self.bits {
            false => Prefovr::PrefetchCompleted,
            true => Prefovr::PrefetchAbort,
        }
    }
    #[doc = "Any previously initiated prefetch will be completed."]
    #[inline(always)]
    pub fn is_prefetch_completed(&self) -> bool {
        *self == Prefovr::PrefetchCompleted
    }
    #[doc = "Any previously initiated prefetch will be aborted, and the next flash line following the current execution address will be prefetched if not already buffered."]
    #[inline(always)]
    pub fn is_prefetch_abort(&self) -> bool {
        *self == Prefovr::PrefetchAbort
    }
}
#[doc = "Field `PREFOVR` writer - Prefetch override. This bit only applies when PREFEN = 1 and a buffered instruction is completing for which the next flash line is not already buffered or being prefetched."]
pub type PrefovrW<'a, REG> = crate::BitWriter<'a, REG, Prefovr>;
impl<'a, REG> PrefovrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Any previously initiated prefetch will be completed."]
    #[inline(always)]
    pub fn prefetch_completed(self) -> &'a mut crate::W<REG> {
        self.variant(Prefovr::PrefetchCompleted)
    }
    #[doc = "Any previously initiated prefetch will be aborted, and the next flash line following the current execution address will be prefetched if not already buffered."]
    #[inline(always)]
    pub fn prefetch_abort(self) -> &'a mut crate::W<REG> {
        self.variant(Prefovr::PrefetchAbort)
    }
}
#[doc = "Flash memory access time. The number of system clocks used for flash accesses is equal to FLASHTIM +1.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Flashtim {
    #[doc = "0: 1 system clock flash access time (for system clock rates up to 12 MHz)."]
    N1ClockCycle = 0,
    #[doc = "1: 2 system clocks flash access time (for system clock rates up to 30 MHz)."]
    N2ClockCycles = 1,
    #[doc = "2: 3 system clocks flash access time (for system clock rates up to 60 MHz)."]
    N3ClockCycles = 2,
    #[doc = "3: 4 system clocks flash access time (for system clock rates up to 85 MHz)."]
    N4ClockCycles = 3,
    #[doc = "4: 5 system clocks flash access time (for system clock rates up to 100 MHz)."]
    N5ClockCycles = 4,
}
impl From<Flashtim> for u8 {
    #[inline(always)]
    fn from(variant: Flashtim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Flashtim {
    type Ux = u8;
}
impl crate::IsEnum for Flashtim {}
#[doc = "Field `FLASHTIM` reader - Flash memory access time. The number of system clocks used for flash accesses is equal to FLASHTIM +1."]
pub type FlashtimR = crate::FieldReader<Flashtim>;
impl FlashtimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Flashtim> {
        match self.bits {
            0 => Some(Flashtim::N1ClockCycle),
            1 => Some(Flashtim::N2ClockCycles),
            2 => Some(Flashtim::N3ClockCycles),
            3 => Some(Flashtim::N4ClockCycles),
            4 => Some(Flashtim::N5ClockCycles),
            _ => None,
        }
    }
    #[doc = "1 system clock flash access time (for system clock rates up to 12 MHz)."]
    #[inline(always)]
    pub fn is_n_1_clock_cycle(&self) -> bool {
        *self == Flashtim::N1ClockCycle
    }
    #[doc = "2 system clocks flash access time (for system clock rates up to 30 MHz)."]
    #[inline(always)]
    pub fn is_n_2_clock_cycles(&self) -> bool {
        *self == Flashtim::N2ClockCycles
    }
    #[doc = "3 system clocks flash access time (for system clock rates up to 60 MHz)."]
    #[inline(always)]
    pub fn is_n_3_clock_cycles(&self) -> bool {
        *self == Flashtim::N3ClockCycles
    }
    #[doc = "4 system clocks flash access time (for system clock rates up to 85 MHz)."]
    #[inline(always)]
    pub fn is_n_4_clock_cycles(&self) -> bool {
        *self == Flashtim::N4ClockCycles
    }
    #[doc = "5 system clocks flash access time (for system clock rates up to 100 MHz)."]
    #[inline(always)]
    pub fn is_n_5_clock_cycles(&self) -> bool {
        *self == Flashtim::N5ClockCycles
    }
}
#[doc = "Field `FLASHTIM` writer - Flash memory access time. The number of system clocks used for flash accesses is equal to FLASHTIM +1."]
pub type FlashtimW<'a, REG> = crate::FieldWriter<'a, REG, 4, Flashtim>;
impl<'a, REG> FlashtimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "1 system clock flash access time (for system clock rates up to 12 MHz)."]
    #[inline(always)]
    pub fn n_1_clock_cycle(self) -> &'a mut crate::W<REG> {
        self.variant(Flashtim::N1ClockCycle)
    }
    #[doc = "2 system clocks flash access time (for system clock rates up to 30 MHz)."]
    #[inline(always)]
    pub fn n_2_clock_cycles(self) -> &'a mut crate::W<REG> {
        self.variant(Flashtim::N2ClockCycles)
    }
    #[doc = "3 system clocks flash access time (for system clock rates up to 60 MHz)."]
    #[inline(always)]
    pub fn n_3_clock_cycles(self) -> &'a mut crate::W<REG> {
        self.variant(Flashtim::N3ClockCycles)
    }
    #[doc = "4 system clocks flash access time (for system clock rates up to 85 MHz)."]
    #[inline(always)]
    pub fn n_4_clock_cycles(self) -> &'a mut crate::W<REG> {
        self.variant(Flashtim::N4ClockCycles)
    }
    #[doc = "5 system clocks flash access time (for system clock rates up to 100 MHz)."]
    #[inline(always)]
    pub fn n_5_clock_cycles(self) -> &'a mut crate::W<REG> {
        self.variant(Flashtim::N5ClockCycles)
    }
}
impl R {
    #[doc = "Bits 0:1 - Instruction fetch configuration. This field determines how flash accelerator buffers are used for instruction fetches."]
    #[inline(always)]
    pub fn fetchcfg(&self) -> FetchcfgR {
        FetchcfgR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Data read configuration. This field determines how flash accelerator buffers are used for data accesses."]
    #[inline(always)]
    pub fn datacfg(&self) -> DatacfgR {
        DatacfgR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Acceleration enable."]
    #[inline(always)]
    pub fn accel(&self) -> AccelR {
        AccelR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Prefetch enable."]
    #[inline(always)]
    pub fn prefen(&self) -> PrefenR {
        PrefenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Prefetch override. This bit only applies when PREFEN = 1 and a buffered instruction is completing for which the next flash line is not already buffered or being prefetched."]
    #[inline(always)]
    pub fn prefovr(&self) -> PrefovrR {
        PrefovrR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 12:15 - Flash memory access time. The number of system clocks used for flash accesses is equal to FLASHTIM +1."]
    #[inline(always)]
    pub fn flashtim(&self) -> FlashtimR {
        FlashtimR::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Instruction fetch configuration. This field determines how flash accelerator buffers are used for instruction fetches."]
    #[inline(always)]
    pub fn fetchcfg(&mut self) -> FetchcfgW<'_, FlashcfgSpec> {
        FetchcfgW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Data read configuration. This field determines how flash accelerator buffers are used for data accesses."]
    #[inline(always)]
    pub fn datacfg(&mut self) -> DatacfgW<'_, FlashcfgSpec> {
        DatacfgW::new(self, 2)
    }
    #[doc = "Bit 4 - Acceleration enable."]
    #[inline(always)]
    pub fn accel(&mut self) -> AccelW<'_, FlashcfgSpec> {
        AccelW::new(self, 4)
    }
    #[doc = "Bit 5 - Prefetch enable."]
    #[inline(always)]
    pub fn prefen(&mut self) -> PrefenW<'_, FlashcfgSpec> {
        PrefenW::new(self, 5)
    }
    #[doc = "Bit 6 - Prefetch override. This bit only applies when PREFEN = 1 and a buffered instruction is completing for which the next flash line is not already buffered or being prefetched."]
    #[inline(always)]
    pub fn prefovr(&mut self) -> PrefovrW<'_, FlashcfgSpec> {
        PrefovrW::new(self, 6)
    }
    #[doc = "Bits 12:15 - Flash memory access time. The number of system clocks used for flash accesses is equal to FLASHTIM +1."]
    #[inline(always)]
    pub fn flashtim(&mut self) -> FlashtimW<'_, FlashcfgSpec> {
        FlashtimW::new(self, 12)
    }
}
#[doc = "Flash wait states configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`flashcfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flashcfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashcfgSpec;
impl crate::RegisterSpec for FlashcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flashcfg::R`](R) reader structure"]
impl crate::Readable for FlashcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`flashcfg::W`](W) writer structure"]
impl crate::Writable for FlashcfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASHCFG to value 0x1a"]
impl crate::Resettable for FlashcfgSpec {
    const RESET_VALUE: u32 = 0x1a;
}
