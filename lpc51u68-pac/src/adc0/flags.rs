#[doc = "Register `FLAGS` reader"]
pub type R = crate::R<FlagsSpec>;
#[doc = "Register `FLAGS` writer"]
pub type W = crate::W<FlagsSpec>;
#[doc = "Field `THCMP0` reader - Threshold comparison event on Channel 0. Set to 1 upon either an out-of-range result or a threshold-crossing result if enabled to do so in the INTEN register. This bit is cleared by writing a 1."]
pub type Thcmp0R = crate::BitReader;
#[doc = "Field `THCMP0` writer - Threshold comparison event on Channel 0. Set to 1 upon either an out-of-range result or a threshold-crossing result if enabled to do so in the INTEN register. This bit is cleared by writing a 1."]
pub type Thcmp0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP1` reader - Threshold comparison event on Channel 1. See description for channel 0."]
pub type Thcmp1R = crate::BitReader;
#[doc = "Field `THCMP1` writer - Threshold comparison event on Channel 1. See description for channel 0."]
pub type Thcmp1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP2` reader - Threshold comparison event on Channel 2. See description for channel 0."]
pub type Thcmp2R = crate::BitReader;
#[doc = "Field `THCMP2` writer - Threshold comparison event on Channel 2. See description for channel 0."]
pub type Thcmp2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP3` reader - Threshold comparison event on Channel 3. See description for channel 0."]
pub type Thcmp3R = crate::BitReader;
#[doc = "Field `THCMP3` writer - Threshold comparison event on Channel 3. See description for channel 0."]
pub type Thcmp3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP4` reader - Threshold comparison event on Channel 4. See description for channel 0."]
pub type Thcmp4R = crate::BitReader;
#[doc = "Field `THCMP4` writer - Threshold comparison event on Channel 4. See description for channel 0."]
pub type Thcmp4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP5` reader - Threshold comparison event on Channel 5. See description for channel 0."]
pub type Thcmp5R = crate::BitReader;
#[doc = "Field `THCMP5` writer - Threshold comparison event on Channel 5. See description for channel 0."]
pub type Thcmp5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP6` reader - Threshold comparison event on Channel 6. See description for channel 0."]
pub type Thcmp6R = crate::BitReader;
#[doc = "Field `THCMP6` writer - Threshold comparison event on Channel 6. See description for channel 0."]
pub type Thcmp6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP7` reader - Threshold comparison event on Channel 7. See description for channel 0."]
pub type Thcmp7R = crate::BitReader;
#[doc = "Field `THCMP7` writer - Threshold comparison event on Channel 7. See description for channel 0."]
pub type Thcmp7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP8` reader - Threshold comparison event on Channel 8. See description for channel 0."]
pub type Thcmp8R = crate::BitReader;
#[doc = "Field `THCMP8` writer - Threshold comparison event on Channel 8. See description for channel 0."]
pub type Thcmp8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP9` reader - Threshold comparison event on Channel 9. See description for channel 0."]
pub type Thcmp9R = crate::BitReader;
#[doc = "Field `THCMP9` writer - Threshold comparison event on Channel 9. See description for channel 0."]
pub type Thcmp9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP10` reader - Threshold comparison event on Channel 10. See description for channel 0."]
pub type Thcmp10R = crate::BitReader;
#[doc = "Field `THCMP10` writer - Threshold comparison event on Channel 10. See description for channel 0."]
pub type Thcmp10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `THCMP11` reader - Threshold comparison event on Channel 11. See description for channel 0."]
pub type Thcmp11R = crate::BitReader;
#[doc = "Field `THCMP11` writer - Threshold comparison event on Channel 11. See description for channel 0."]
pub type Thcmp11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVERRUN0` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 0"]
pub type Overrun0R = crate::BitReader;
#[doc = "Field `OVERRUN1` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 1"]
pub type Overrun1R = crate::BitReader;
#[doc = "Field `OVERRUN2` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 2"]
pub type Overrun2R = crate::BitReader;
#[doc = "Field `OVERRUN3` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 3"]
pub type Overrun3R = crate::BitReader;
#[doc = "Field `OVERRUN4` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 4"]
pub type Overrun4R = crate::BitReader;
#[doc = "Field `OVERRUN5` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 5"]
pub type Overrun5R = crate::BitReader;
#[doc = "Field `OVERRUN6` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 6"]
pub type Overrun6R = crate::BitReader;
#[doc = "Field `OVERRUN7` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 7"]
pub type Overrun7R = crate::BitReader;
#[doc = "Field `OVERRUN8` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 8"]
pub type Overrun8R = crate::BitReader;
#[doc = "Field `OVERRUN9` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 9"]
pub type Overrun9R = crate::BitReader;
#[doc = "Field `OVERRUN10` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 10"]
pub type Overrun10R = crate::BitReader;
#[doc = "Field `OVERRUN11` reader - Mirrors the OVERRRUN status flag from the result register for ADC channel 11"]
pub type Overrun11R = crate::BitReader;
#[doc = "Field `SEQA_OVR` reader - Mirrors the global OVERRUN status flag in the SEQA_GDAT register"]
pub type SeqaOvrR = crate::BitReader;
#[doc = "Field `SEQB_OVR` reader - Mirrors the global OVERRUN status flag in the SEQB_GDAT register"]
pub type SeqbOvrR = crate::BitReader;
#[doc = "Field `SEQA_INT` reader - Sequence A interrupt/DMA trigger. If the MODE bit in the SEQA_CTRL register is 0, this flag will mirror the DATAVALID bit in the sequence A global data register (SEQA_GDAT), which is set at the end of every ADC conversion performed as part of sequence A. It will be cleared automatically when the SEQA_GDAT register is read. If the MODE bit in the SEQA_CTRL register is 1, this flag will be set upon completion of an entire A sequence. In this case it must be cleared by writing a 1 to this SEQA_INT bit. This interrupt must be enabled in the INTEN register."]
pub type SeqaIntR = crate::BitReader;
#[doc = "Field `SEQB_INT` reader - Sequence A interrupt/DMA trigger. If the MODE bit in the SEQB_CTRL register is 0, this flag will mirror the DATAVALID bit in the sequence A global data register (SEQB_GDAT), which is set at the end of every ADC conversion performed as part of sequence B. It will be cleared automatically when the SEQB_GDAT register is read. If the MODE bit in the SEQB_CTRL register is 1, this flag will be set upon completion of an entire B sequence. In this case it must be cleared by writing a 1 to this SEQB_INT bit. This interrupt must be enabled in the INTEN register."]
pub type SeqbIntR = crate::BitReader;
#[doc = "Field `THCMP_INT` reader - Threshold Comparison Interrupt. This bit will be set if any of the THCMP flags in the lower bits of this register are set to 1 (due to an enabled out-of-range or threshold-crossing event on any channel). Each type of threshold comparison interrupt on each channel must be individually enabled in the INTEN register to cause this interrupt. This bit will be cleared when all of the individual threshold flags are cleared via writing 1s to those bits."]
pub type ThcmpIntR = crate::BitReader;
#[doc = "Field `OVR_INT` reader - Overrun Interrupt flag. Any overrun bit in any of the individual channel data registers will cause this interrupt. In addition, if the MODE bit in either of the SEQn_CTRL registers is 0 then the OVERRUN bit in the corresponding SEQn_GDAT register will also cause this interrupt. This interrupt must be enabled in the INTEN register. This bit will be cleared when all of the individual overrun bits have been cleared via reading the corresponding data registers."]
pub type OvrIntR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Threshold comparison event on Channel 0. Set to 1 upon either an out-of-range result or a threshold-crossing result if enabled to do so in the INTEN register. This bit is cleared by writing a 1."]
    #[inline(always)]
    pub fn thcmp0(&self) -> Thcmp0R {
        Thcmp0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Threshold comparison event on Channel 1. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp1(&self) -> Thcmp1R {
        Thcmp1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Threshold comparison event on Channel 2. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp2(&self) -> Thcmp2R {
        Thcmp2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Threshold comparison event on Channel 3. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp3(&self) -> Thcmp3R {
        Thcmp3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Threshold comparison event on Channel 4. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp4(&self) -> Thcmp4R {
        Thcmp4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Threshold comparison event on Channel 5. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp5(&self) -> Thcmp5R {
        Thcmp5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Threshold comparison event on Channel 6. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp6(&self) -> Thcmp6R {
        Thcmp6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Threshold comparison event on Channel 7. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp7(&self) -> Thcmp7R {
        Thcmp7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Threshold comparison event on Channel 8. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp8(&self) -> Thcmp8R {
        Thcmp8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Threshold comparison event on Channel 9. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp9(&self) -> Thcmp9R {
        Thcmp9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Threshold comparison event on Channel 10. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp10(&self) -> Thcmp10R {
        Thcmp10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Threshold comparison event on Channel 11. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp11(&self) -> Thcmp11R {
        Thcmp11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Mirrors the OVERRRUN status flag from the result register for ADC channel 0"]
    #[inline(always)]
    pub fn overrun0(&self) -> Overrun0R {
        Overrun0R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Mirrors the OVERRRUN status flag from the result register for ADC channel 1"]
    #[inline(always)]
    pub fn overrun1(&self) -> Overrun1R {
        Overrun1R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Mirrors the OVERRRUN status flag from the result register for ADC channel 2"]
    #[inline(always)]
    pub fn overrun2(&self) -> Overrun2R {
        Overrun2R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Mirrors the OVERRRUN status flag from the result register for ADC channel 3"]
    #[inline(always)]
    pub fn overrun3(&self) -> Overrun3R {
        Overrun3R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Mirrors the OVERRRUN status flag from the result register for ADC channel 4"]
    #[inline(always)]
    pub fn overrun4(&self) -> Overrun4R {
        Overrun4R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Mirrors the OVERRRUN status flag from the result register for ADC channel 5"]
    #[inline(always)]
    pub fn overrun5(&self) -> Overrun5R {
        Overrun5R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Mirrors the OVERRRUN status flag from the result register for ADC channel 6"]
    #[inline(always)]
    pub fn overrun6(&self) -> Overrun6R {
        Overrun6R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Mirrors the OVERRRUN status flag from the result register for ADC channel 7"]
    #[inline(always)]
    pub fn overrun7(&self) -> Overrun7R {
        Overrun7R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Mirrors the OVERRRUN status flag from the result register for ADC channel 8"]
    #[inline(always)]
    pub fn overrun8(&self) -> Overrun8R {
        Overrun8R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Mirrors the OVERRRUN status flag from the result register for ADC channel 9"]
    #[inline(always)]
    pub fn overrun9(&self) -> Overrun9R {
        Overrun9R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Mirrors the OVERRRUN status flag from the result register for ADC channel 10"]
    #[inline(always)]
    pub fn overrun10(&self) -> Overrun10R {
        Overrun10R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Mirrors the OVERRRUN status flag from the result register for ADC channel 11"]
    #[inline(always)]
    pub fn overrun11(&self) -> Overrun11R {
        Overrun11R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Mirrors the global OVERRUN status flag in the SEQA_GDAT register"]
    #[inline(always)]
    pub fn seqa_ovr(&self) -> SeqaOvrR {
        SeqaOvrR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Mirrors the global OVERRUN status flag in the SEQB_GDAT register"]
    #[inline(always)]
    pub fn seqb_ovr(&self) -> SeqbOvrR {
        SeqbOvrR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 28 - Sequence A interrupt/DMA trigger. If the MODE bit in the SEQA_CTRL register is 0, this flag will mirror the DATAVALID bit in the sequence A global data register (SEQA_GDAT), which is set at the end of every ADC conversion performed as part of sequence A. It will be cleared automatically when the SEQA_GDAT register is read. If the MODE bit in the SEQA_CTRL register is 1, this flag will be set upon completion of an entire A sequence. In this case it must be cleared by writing a 1 to this SEQA_INT bit. This interrupt must be enabled in the INTEN register."]
    #[inline(always)]
    pub fn seqa_int(&self) -> SeqaIntR {
        SeqaIntR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Sequence A interrupt/DMA trigger. If the MODE bit in the SEQB_CTRL register is 0, this flag will mirror the DATAVALID bit in the sequence A global data register (SEQB_GDAT), which is set at the end of every ADC conversion performed as part of sequence B. It will be cleared automatically when the SEQB_GDAT register is read. If the MODE bit in the SEQB_CTRL register is 1, this flag will be set upon completion of an entire B sequence. In this case it must be cleared by writing a 1 to this SEQB_INT bit. This interrupt must be enabled in the INTEN register."]
    #[inline(always)]
    pub fn seqb_int(&self) -> SeqbIntR {
        SeqbIntR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Threshold Comparison Interrupt. This bit will be set if any of the THCMP flags in the lower bits of this register are set to 1 (due to an enabled out-of-range or threshold-crossing event on any channel). Each type of threshold comparison interrupt on each channel must be individually enabled in the INTEN register to cause this interrupt. This bit will be cleared when all of the individual threshold flags are cleared via writing 1s to those bits."]
    #[inline(always)]
    pub fn thcmp_int(&self) -> ThcmpIntR {
        ThcmpIntR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Overrun Interrupt flag. Any overrun bit in any of the individual channel data registers will cause this interrupt. In addition, if the MODE bit in either of the SEQn_CTRL registers is 0 then the OVERRUN bit in the corresponding SEQn_GDAT register will also cause this interrupt. This interrupt must be enabled in the INTEN register. This bit will be cleared when all of the individual overrun bits have been cleared via reading the corresponding data registers."]
    #[inline(always)]
    pub fn ovr_int(&self) -> OvrIntR {
        OvrIntR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Threshold comparison event on Channel 0. Set to 1 upon either an out-of-range result or a threshold-crossing result if enabled to do so in the INTEN register. This bit is cleared by writing a 1."]
    #[inline(always)]
    pub fn thcmp0(&mut self) -> Thcmp0W<'_, FlagsSpec> {
        Thcmp0W::new(self, 0)
    }
    #[doc = "Bit 1 - Threshold comparison event on Channel 1. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp1(&mut self) -> Thcmp1W<'_, FlagsSpec> {
        Thcmp1W::new(self, 1)
    }
    #[doc = "Bit 2 - Threshold comparison event on Channel 2. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp2(&mut self) -> Thcmp2W<'_, FlagsSpec> {
        Thcmp2W::new(self, 2)
    }
    #[doc = "Bit 3 - Threshold comparison event on Channel 3. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp3(&mut self) -> Thcmp3W<'_, FlagsSpec> {
        Thcmp3W::new(self, 3)
    }
    #[doc = "Bit 4 - Threshold comparison event on Channel 4. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp4(&mut self) -> Thcmp4W<'_, FlagsSpec> {
        Thcmp4W::new(self, 4)
    }
    #[doc = "Bit 5 - Threshold comparison event on Channel 5. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp5(&mut self) -> Thcmp5W<'_, FlagsSpec> {
        Thcmp5W::new(self, 5)
    }
    #[doc = "Bit 6 - Threshold comparison event on Channel 6. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp6(&mut self) -> Thcmp6W<'_, FlagsSpec> {
        Thcmp6W::new(self, 6)
    }
    #[doc = "Bit 7 - Threshold comparison event on Channel 7. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp7(&mut self) -> Thcmp7W<'_, FlagsSpec> {
        Thcmp7W::new(self, 7)
    }
    #[doc = "Bit 8 - Threshold comparison event on Channel 8. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp8(&mut self) -> Thcmp8W<'_, FlagsSpec> {
        Thcmp8W::new(self, 8)
    }
    #[doc = "Bit 9 - Threshold comparison event on Channel 9. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp9(&mut self) -> Thcmp9W<'_, FlagsSpec> {
        Thcmp9W::new(self, 9)
    }
    #[doc = "Bit 10 - Threshold comparison event on Channel 10. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp10(&mut self) -> Thcmp10W<'_, FlagsSpec> {
        Thcmp10W::new(self, 10)
    }
    #[doc = "Bit 11 - Threshold comparison event on Channel 11. See description for channel 0."]
    #[inline(always)]
    pub fn thcmp11(&mut self) -> Thcmp11W<'_, FlagsSpec> {
        Thcmp11W::new(self, 11)
    }
}
#[doc = "ADC Flags register. Contains the four interrupt/DMA trigger flags and the individual component overrun and threshold-compare flags. (The overrun bits replicate information stored in the result registers).\n\nYou can [`read`](crate::Reg::read) this register and get [`flags::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flags::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlagsSpec;
impl crate::RegisterSpec for FlagsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flags::R`](R) reader structure"]
impl crate::Readable for FlagsSpec {}
#[doc = "`write(|w| ..)` method takes [`flags::W`](W) writer structure"]
impl crate::Writable for FlagsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLAGS to value 0"]
impl crate::Resettable for FlagsSpec {}
