#[doc = "Register `INTEN` reader"]
pub type R = crate::R<IntenSpec>;
#[doc = "Register `INTEN` writer"]
pub type W = crate::W<IntenSpec>;
#[doc = "Sequence A interrupt enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeqaInten {
    #[doc = "0: Disabled. The sequence A interrupt/DMA trigger is disabled."]
    Disabled = 0,
    #[doc = "1: Enabled. The sequence A interrupt/DMA trigger is enabled and will be asserted either upon completion of each individual conversion performed as part of sequence A, or upon completion of the entire A sequence of conversions, depending on the MODE bit in the SEQA_CTRL register."]
    Enabled = 1,
}
impl From<SeqaInten> for bool {
    #[inline(always)]
    fn from(variant: SeqaInten) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEQA_INTEN` reader - Sequence A interrupt enable."]
pub type SeqaIntenR = crate::BitReader<SeqaInten>;
impl SeqaIntenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SeqaInten {
        match self.bits {
            false => SeqaInten::Disabled,
            true => SeqaInten::Enabled,
        }
    }
    #[doc = "Disabled. The sequence A interrupt/DMA trigger is disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == SeqaInten::Disabled
    }
    #[doc = "Enabled. The sequence A interrupt/DMA trigger is enabled and will be asserted either upon completion of each individual conversion performed as part of sequence A, or upon completion of the entire A sequence of conversions, depending on the MODE bit in the SEQA_CTRL register."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == SeqaInten::Enabled
    }
}
#[doc = "Field `SEQA_INTEN` writer - Sequence A interrupt enable."]
pub type SeqaIntenW<'a, REG> = crate::BitWriter<'a, REG, SeqaInten>;
impl<'a, REG> SeqaIntenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disabled. The sequence A interrupt/DMA trigger is disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(SeqaInten::Disabled)
    }
    #[doc = "Enabled. The sequence A interrupt/DMA trigger is enabled and will be asserted either upon completion of each individual conversion performed as part of sequence A, or upon completion of the entire A sequence of conversions, depending on the MODE bit in the SEQA_CTRL register."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(SeqaInten::Enabled)
    }
}
#[doc = "Sequence B interrupt enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeqbInten {
    #[doc = "0: Disabled. The sequence B interrupt/DMA trigger is disabled."]
    Disabled = 0,
    #[doc = "1: Enabled. The sequence B interrupt/DMA trigger is enabled and will be asserted either upon completion of each individual conversion performed as part of sequence B, or upon completion of the entire B sequence of conversions, depending on the MODE bit in the SEQB_CTRL register."]
    Enabled = 1,
}
impl From<SeqbInten> for bool {
    #[inline(always)]
    fn from(variant: SeqbInten) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEQB_INTEN` reader - Sequence B interrupt enable."]
pub type SeqbIntenR = crate::BitReader<SeqbInten>;
impl SeqbIntenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SeqbInten {
        match self.bits {
            false => SeqbInten::Disabled,
            true => SeqbInten::Enabled,
        }
    }
    #[doc = "Disabled. The sequence B interrupt/DMA trigger is disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == SeqbInten::Disabled
    }
    #[doc = "Enabled. The sequence B interrupt/DMA trigger is enabled and will be asserted either upon completion of each individual conversion performed as part of sequence B, or upon completion of the entire B sequence of conversions, depending on the MODE bit in the SEQB_CTRL register."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == SeqbInten::Enabled
    }
}
#[doc = "Field `SEQB_INTEN` writer - Sequence B interrupt enable."]
pub type SeqbIntenW<'a, REG> = crate::BitWriter<'a, REG, SeqbInten>;
impl<'a, REG> SeqbIntenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disabled. The sequence B interrupt/DMA trigger is disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(SeqbInten::Disabled)
    }
    #[doc = "Enabled. The sequence B interrupt/DMA trigger is enabled and will be asserted either upon completion of each individual conversion performed as part of sequence B, or upon completion of the entire B sequence of conversions, depending on the MODE bit in the SEQB_CTRL register."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(SeqbInten::Enabled)
    }
}
#[doc = "Overrun interrupt enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OvrInten {
    #[doc = "0: Disabled. The overrun interrupt is disabled."]
    Disabled = 0,
    #[doc = "1: Enabled. The overrun interrupt is enabled. Detection of an overrun condition on any of the 12 channel data registers will cause an overrun interrupt/DMA trigger. In addition, if the MODE bit for a particular sequence is 0, then an overrun in the global data register for that sequence will also cause this interrupt/DMA trigger to be asserted."]
    Enabled = 1,
}
impl From<OvrInten> for bool {
    #[inline(always)]
    fn from(variant: OvrInten) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OVR_INTEN` reader - Overrun interrupt enable."]
pub type OvrIntenR = crate::BitReader<OvrInten>;
impl OvrIntenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OvrInten {
        match self.bits {
            false => OvrInten::Disabled,
            true => OvrInten::Enabled,
        }
    }
    #[doc = "Disabled. The overrun interrupt is disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == OvrInten::Disabled
    }
    #[doc = "Enabled. The overrun interrupt is enabled. Detection of an overrun condition on any of the 12 channel data registers will cause an overrun interrupt/DMA trigger. In addition, if the MODE bit for a particular sequence is 0, then an overrun in the global data register for that sequence will also cause this interrupt/DMA trigger to be asserted."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == OvrInten::Enabled
    }
}
#[doc = "Field `OVR_INTEN` writer - Overrun interrupt enable."]
pub type OvrIntenW<'a, REG> = crate::BitWriter<'a, REG, OvrInten>;
impl<'a, REG> OvrIntenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disabled. The overrun interrupt is disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(OvrInten::Disabled)
    }
    #[doc = "Enabled. The overrun interrupt is enabled. Detection of an overrun condition on any of the 12 channel data registers will cause an overrun interrupt/DMA trigger. In addition, if the MODE bit for a particular sequence is 0, then an overrun in the global data register for that sequence will also cause this interrupt/DMA trigger to be asserted."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(OvrInten::Enabled)
    }
}
#[doc = "Threshold comparison interrupt enable for channel 0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Adcmpinten0 {
    #[doc = "0: Disabled."]
    Disabled = 0,
    #[doc = "1: Outside threshold."]
    OutsideThreshold = 1,
    #[doc = "2: Crossing threshold."]
    CrossingThreshold = 2,
}
impl From<Adcmpinten0> for u8 {
    #[inline(always)]
    fn from(variant: Adcmpinten0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Adcmpinten0 {
    type Ux = u8;
}
impl crate::IsEnum for Adcmpinten0 {}
#[doc = "Field `ADCMPINTEN0` reader - Threshold comparison interrupt enable for channel 0."]
pub type Adcmpinten0R = crate::FieldReader<Adcmpinten0>;
impl Adcmpinten0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Adcmpinten0> {
        match self.bits {
            0 => Some(Adcmpinten0::Disabled),
            1 => Some(Adcmpinten0::OutsideThreshold),
            2 => Some(Adcmpinten0::CrossingThreshold),
            _ => None,
        }
    }
    #[doc = "Disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Adcmpinten0::Disabled
    }
    #[doc = "Outside threshold."]
    #[inline(always)]
    pub fn is_outside_threshold(&self) -> bool {
        *self == Adcmpinten0::OutsideThreshold
    }
    #[doc = "Crossing threshold."]
    #[inline(always)]
    pub fn is_crossing_threshold(&self) -> bool {
        *self == Adcmpinten0::CrossingThreshold
    }
}
#[doc = "Field `ADCMPINTEN0` writer - Threshold comparison interrupt enable for channel 0."]
pub type Adcmpinten0W<'a, REG> = crate::FieldWriter<'a, REG, 2, Adcmpinten0>;
impl<'a, REG> Adcmpinten0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Adcmpinten0::Disabled)
    }
    #[doc = "Outside threshold."]
    #[inline(always)]
    pub fn outside_threshold(self) -> &'a mut crate::W<REG> {
        self.variant(Adcmpinten0::OutsideThreshold)
    }
    #[doc = "Crossing threshold."]
    #[inline(always)]
    pub fn crossing_threshold(self) -> &'a mut crate::W<REG> {
        self.variant(Adcmpinten0::CrossingThreshold)
    }
}
#[doc = "Field `ADCMPINTEN1` reader - Channel 1 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten1R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN1` writer - Channel 1 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN2` reader - Channel 2 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten2R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN2` writer - Channel 2 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN3` reader - Channel 3 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten3R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN3` writer - Channel 3 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN4` reader - Channel 4 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten4R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN4` writer - Channel 4 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten4W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN5` reader - Channel 5 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten5R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN5` writer - Channel 5 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten5W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN6` reader - Channel 6 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten6R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN6` writer - Channel 6 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten6W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN7` reader - Channel 7 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten7R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN7` writer - Channel 7 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten7W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN8` reader - Channel 8 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten8R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN8` writer - Channel 8 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten8W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN9` reader - Channel 9 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten9R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN9` writer - Channel 9 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten9W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN10` reader - Channel 10 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten10R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN10` writer - Channel 10 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten10W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADCMPINTEN11` reader - Channel 21 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten11R = crate::FieldReader;
#[doc = "Field `ADCMPINTEN11` writer - Channel 21 threshold comparison interrupt enable. See description for channel 0."]
pub type Adcmpinten11W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0 - Sequence A interrupt enable."]
    #[inline(always)]
    pub fn seqa_inten(&self) -> SeqaIntenR {
        SeqaIntenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Sequence B interrupt enable."]
    #[inline(always)]
    pub fn seqb_inten(&self) -> SeqbIntenR {
        SeqbIntenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Overrun interrupt enable."]
    #[inline(always)]
    pub fn ovr_inten(&self) -> OvrIntenR {
        OvrIntenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - Threshold comparison interrupt enable for channel 0."]
    #[inline(always)]
    pub fn adcmpinten0(&self) -> Adcmpinten0R {
        Adcmpinten0R::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 5:6 - Channel 1 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten1(&self) -> Adcmpinten1R {
        Adcmpinten1R::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bits 7:8 - Channel 2 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten2(&self) -> Adcmpinten2R {
        Adcmpinten2R::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:10 - Channel 3 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten3(&self) -> Adcmpinten3R {
        Adcmpinten3R::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bits 11:12 - Channel 4 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten4(&self) -> Adcmpinten4R {
        Adcmpinten4R::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14 - Channel 5 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten5(&self) -> Adcmpinten5R {
        Adcmpinten5R::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bits 15:16 - Channel 6 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten6(&self) -> Adcmpinten6R {
        Adcmpinten6R::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bits 17:18 - Channel 7 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten7(&self) -> Adcmpinten7R {
        Adcmpinten7R::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bits 19:20 - Channel 8 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten8(&self) -> Adcmpinten8R {
        Adcmpinten8R::new(((self.bits >> 19) & 3) as u8)
    }
    #[doc = "Bits 21:22 - Channel 9 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten9(&self) -> Adcmpinten9R {
        Adcmpinten9R::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:24 - Channel 10 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten10(&self) -> Adcmpinten10R {
        Adcmpinten10R::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:26 - Channel 21 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten11(&self) -> Adcmpinten11R {
        Adcmpinten11R::new(((self.bits >> 25) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Sequence A interrupt enable."]
    #[inline(always)]
    pub fn seqa_inten(&mut self) -> SeqaIntenW<'_, IntenSpec> {
        SeqaIntenW::new(self, 0)
    }
    #[doc = "Bit 1 - Sequence B interrupt enable."]
    #[inline(always)]
    pub fn seqb_inten(&mut self) -> SeqbIntenW<'_, IntenSpec> {
        SeqbIntenW::new(self, 1)
    }
    #[doc = "Bit 2 - Overrun interrupt enable."]
    #[inline(always)]
    pub fn ovr_inten(&mut self) -> OvrIntenW<'_, IntenSpec> {
        OvrIntenW::new(self, 2)
    }
    #[doc = "Bits 3:4 - Threshold comparison interrupt enable for channel 0."]
    #[inline(always)]
    pub fn adcmpinten0(&mut self) -> Adcmpinten0W<'_, IntenSpec> {
        Adcmpinten0W::new(self, 3)
    }
    #[doc = "Bits 5:6 - Channel 1 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten1(&mut self) -> Adcmpinten1W<'_, IntenSpec> {
        Adcmpinten1W::new(self, 5)
    }
    #[doc = "Bits 7:8 - Channel 2 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten2(&mut self) -> Adcmpinten2W<'_, IntenSpec> {
        Adcmpinten2W::new(self, 7)
    }
    #[doc = "Bits 9:10 - Channel 3 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten3(&mut self) -> Adcmpinten3W<'_, IntenSpec> {
        Adcmpinten3W::new(self, 9)
    }
    #[doc = "Bits 11:12 - Channel 4 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten4(&mut self) -> Adcmpinten4W<'_, IntenSpec> {
        Adcmpinten4W::new(self, 11)
    }
    #[doc = "Bits 13:14 - Channel 5 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten5(&mut self) -> Adcmpinten5W<'_, IntenSpec> {
        Adcmpinten5W::new(self, 13)
    }
    #[doc = "Bits 15:16 - Channel 6 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten6(&mut self) -> Adcmpinten6W<'_, IntenSpec> {
        Adcmpinten6W::new(self, 15)
    }
    #[doc = "Bits 17:18 - Channel 7 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten7(&mut self) -> Adcmpinten7W<'_, IntenSpec> {
        Adcmpinten7W::new(self, 17)
    }
    #[doc = "Bits 19:20 - Channel 8 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten8(&mut self) -> Adcmpinten8W<'_, IntenSpec> {
        Adcmpinten8W::new(self, 19)
    }
    #[doc = "Bits 21:22 - Channel 9 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten9(&mut self) -> Adcmpinten9W<'_, IntenSpec> {
        Adcmpinten9W::new(self, 21)
    }
    #[doc = "Bits 23:24 - Channel 10 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten10(&mut self) -> Adcmpinten10W<'_, IntenSpec> {
        Adcmpinten10W::new(self, 23)
    }
    #[doc = "Bits 25:26 - Channel 21 threshold comparison interrupt enable. See description for channel 0."]
    #[inline(always)]
    pub fn adcmpinten11(&mut self) -> Adcmpinten11W<'_, IntenSpec> {
        Adcmpinten11W::new(self, 25)
    }
}
#[doc = "ADC Interrupt Enable register. This register contains enable bits that enable the sequence-A, sequence-B, threshold compare and data overrun interrupts to be generated.\n\nYou can [`read`](crate::Reg::read) this register and get [`inten::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inten::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntenSpec;
impl crate::RegisterSpec for IntenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`inten::R`](R) reader structure"]
impl crate::Readable for IntenSpec {}
#[doc = "`write(|w| ..)` method takes [`inten::W`](W) writer structure"]
impl crate::Writable for IntenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INTEN to value 0"]
impl crate::Resettable for IntenSpec {}
