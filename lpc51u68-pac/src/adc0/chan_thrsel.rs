#[doc = "Register `CHAN_THRSEL` reader"]
pub type R = crate::R<ChanThrselSpec>;
#[doc = "Register `CHAN_THRSEL` writer"]
pub type W = crate::W<ChanThrselSpec>;
#[doc = "Threshold select for channel 0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ch0Thrsel {
    #[doc = "0: Threshold 0. Results for this channel will be compared against the threshold levels indicated in the THR0_LOW and THR0_HIGH registers."]
    Threshold0 = 0,
    #[doc = "1: Threshold 1. Results for this channel will be compared against the threshold levels indicated in the THR1_LOW and THR1_HIGH registers."]
    Threshold1 = 1,
}
impl From<Ch0Thrsel> for bool {
    #[inline(always)]
    fn from(variant: Ch0Thrsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CH0_THRSEL` reader - Threshold select for channel 0."]
pub type Ch0ThrselR = crate::BitReader<Ch0Thrsel>;
impl Ch0ThrselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ch0Thrsel {
        match self.bits {
            false => Ch0Thrsel::Threshold0,
            true => Ch0Thrsel::Threshold1,
        }
    }
    #[doc = "Threshold 0. Results for this channel will be compared against the threshold levels indicated in the THR0_LOW and THR0_HIGH registers."]
    #[inline(always)]
    pub fn is_threshold0(&self) -> bool {
        *self == Ch0Thrsel::Threshold0
    }
    #[doc = "Threshold 1. Results for this channel will be compared against the threshold levels indicated in the THR1_LOW and THR1_HIGH registers."]
    #[inline(always)]
    pub fn is_threshold1(&self) -> bool {
        *self == Ch0Thrsel::Threshold1
    }
}
#[doc = "Field `CH0_THRSEL` writer - Threshold select for channel 0."]
pub type Ch0ThrselW<'a, REG> = crate::BitWriter<'a, REG, Ch0Thrsel>;
impl<'a, REG> Ch0ThrselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Threshold 0. Results for this channel will be compared against the threshold levels indicated in the THR0_LOW and THR0_HIGH registers."]
    #[inline(always)]
    pub fn threshold0(self) -> &'a mut crate::W<REG> {
        self.variant(Ch0Thrsel::Threshold0)
    }
    #[doc = "Threshold 1. Results for this channel will be compared against the threshold levels indicated in the THR1_LOW and THR1_HIGH registers."]
    #[inline(always)]
    pub fn threshold1(self) -> &'a mut crate::W<REG> {
        self.variant(Ch0Thrsel::Threshold1)
    }
}
#[doc = "Field `CH1_THRSEL` reader - Threshold select for channel 1. See description for channel 0."]
pub type Ch1ThrselR = crate::BitReader;
#[doc = "Field `CH1_THRSEL` writer - Threshold select for channel 1. See description for channel 0."]
pub type Ch1ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH2_THRSEL` reader - Threshold select for channel 2. See description for channel 0."]
pub type Ch2ThrselR = crate::BitReader;
#[doc = "Field `CH2_THRSEL` writer - Threshold select for channel 2. See description for channel 0."]
pub type Ch2ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH3_THRSEL` reader - Threshold select for channel 3. See description for channel 0."]
pub type Ch3ThrselR = crate::BitReader;
#[doc = "Field `CH3_THRSEL` writer - Threshold select for channel 3. See description for channel 0."]
pub type Ch3ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH4_THRSEL` reader - Threshold select for channel 4. See description for channel 0."]
pub type Ch4ThrselR = crate::BitReader;
#[doc = "Field `CH4_THRSEL` writer - Threshold select for channel 4. See description for channel 0."]
pub type Ch4ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH5_THRSEL` reader - Threshold select for channel 5. See description for channel 0."]
pub type Ch5ThrselR = crate::BitReader;
#[doc = "Field `CH5_THRSEL` writer - Threshold select for channel 5. See description for channel 0."]
pub type Ch5ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH6_THRSEL` reader - Threshold select for channel 6. See description for channel 0."]
pub type Ch6ThrselR = crate::BitReader;
#[doc = "Field `CH6_THRSEL` writer - Threshold select for channel 6. See description for channel 0."]
pub type Ch6ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH7_THRSEL` reader - Threshold select for channel 7. See description for channel 0."]
pub type Ch7ThrselR = crate::BitReader;
#[doc = "Field `CH7_THRSEL` writer - Threshold select for channel 7. See description for channel 0."]
pub type Ch7ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH8_THRSEL` reader - Threshold select for channel 8. See description for channel 0."]
pub type Ch8ThrselR = crate::BitReader;
#[doc = "Field `CH8_THRSEL` writer - Threshold select for channel 8. See description for channel 0."]
pub type Ch8ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH9_THRSEL` reader - Threshold select for channel 9. See description for channel 0."]
pub type Ch9ThrselR = crate::BitReader;
#[doc = "Field `CH9_THRSEL` writer - Threshold select for channel 9. See description for channel 0."]
pub type Ch9ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH10_THRSEL` reader - Threshold select for channel 10. See description for channel 0."]
pub type Ch10ThrselR = crate::BitReader;
#[doc = "Field `CH10_THRSEL` writer - Threshold select for channel 10. See description for channel 0."]
pub type Ch10ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH11_THRSEL` reader - Threshold select for channel 11. See description for channel 0."]
pub type Ch11ThrselR = crate::BitReader;
#[doc = "Field `CH11_THRSEL` writer - Threshold select for channel 11. See description for channel 0."]
pub type Ch11ThrselW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Threshold select for channel 0."]
    #[inline(always)]
    pub fn ch0_thrsel(&self) -> Ch0ThrselR {
        Ch0ThrselR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Threshold select for channel 1. See description for channel 0."]
    #[inline(always)]
    pub fn ch1_thrsel(&self) -> Ch1ThrselR {
        Ch1ThrselR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Threshold select for channel 2. See description for channel 0."]
    #[inline(always)]
    pub fn ch2_thrsel(&self) -> Ch2ThrselR {
        Ch2ThrselR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Threshold select for channel 3. See description for channel 0."]
    #[inline(always)]
    pub fn ch3_thrsel(&self) -> Ch3ThrselR {
        Ch3ThrselR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Threshold select for channel 4. See description for channel 0."]
    #[inline(always)]
    pub fn ch4_thrsel(&self) -> Ch4ThrselR {
        Ch4ThrselR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Threshold select for channel 5. See description for channel 0."]
    #[inline(always)]
    pub fn ch5_thrsel(&self) -> Ch5ThrselR {
        Ch5ThrselR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Threshold select for channel 6. See description for channel 0."]
    #[inline(always)]
    pub fn ch6_thrsel(&self) -> Ch6ThrselR {
        Ch6ThrselR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Threshold select for channel 7. See description for channel 0."]
    #[inline(always)]
    pub fn ch7_thrsel(&self) -> Ch7ThrselR {
        Ch7ThrselR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Threshold select for channel 8. See description for channel 0."]
    #[inline(always)]
    pub fn ch8_thrsel(&self) -> Ch8ThrselR {
        Ch8ThrselR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Threshold select for channel 9. See description for channel 0."]
    #[inline(always)]
    pub fn ch9_thrsel(&self) -> Ch9ThrselR {
        Ch9ThrselR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Threshold select for channel 10. See description for channel 0."]
    #[inline(always)]
    pub fn ch10_thrsel(&self) -> Ch10ThrselR {
        Ch10ThrselR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Threshold select for channel 11. See description for channel 0."]
    #[inline(always)]
    pub fn ch11_thrsel(&self) -> Ch11ThrselR {
        Ch11ThrselR::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Threshold select for channel 0."]
    #[inline(always)]
    pub fn ch0_thrsel(&mut self) -> Ch0ThrselW<'_, ChanThrselSpec> {
        Ch0ThrselW::new(self, 0)
    }
    #[doc = "Bit 1 - Threshold select for channel 1. See description for channel 0."]
    #[inline(always)]
    pub fn ch1_thrsel(&mut self) -> Ch1ThrselW<'_, ChanThrselSpec> {
        Ch1ThrselW::new(self, 1)
    }
    #[doc = "Bit 2 - Threshold select for channel 2. See description for channel 0."]
    #[inline(always)]
    pub fn ch2_thrsel(&mut self) -> Ch2ThrselW<'_, ChanThrselSpec> {
        Ch2ThrselW::new(self, 2)
    }
    #[doc = "Bit 3 - Threshold select for channel 3. See description for channel 0."]
    #[inline(always)]
    pub fn ch3_thrsel(&mut self) -> Ch3ThrselW<'_, ChanThrselSpec> {
        Ch3ThrselW::new(self, 3)
    }
    #[doc = "Bit 4 - Threshold select for channel 4. See description for channel 0."]
    #[inline(always)]
    pub fn ch4_thrsel(&mut self) -> Ch4ThrselW<'_, ChanThrselSpec> {
        Ch4ThrselW::new(self, 4)
    }
    #[doc = "Bit 5 - Threshold select for channel 5. See description for channel 0."]
    #[inline(always)]
    pub fn ch5_thrsel(&mut self) -> Ch5ThrselW<'_, ChanThrselSpec> {
        Ch5ThrselW::new(self, 5)
    }
    #[doc = "Bit 6 - Threshold select for channel 6. See description for channel 0."]
    #[inline(always)]
    pub fn ch6_thrsel(&mut self) -> Ch6ThrselW<'_, ChanThrselSpec> {
        Ch6ThrselW::new(self, 6)
    }
    #[doc = "Bit 7 - Threshold select for channel 7. See description for channel 0."]
    #[inline(always)]
    pub fn ch7_thrsel(&mut self) -> Ch7ThrselW<'_, ChanThrselSpec> {
        Ch7ThrselW::new(self, 7)
    }
    #[doc = "Bit 8 - Threshold select for channel 8. See description for channel 0."]
    #[inline(always)]
    pub fn ch8_thrsel(&mut self) -> Ch8ThrselW<'_, ChanThrselSpec> {
        Ch8ThrselW::new(self, 8)
    }
    #[doc = "Bit 9 - Threshold select for channel 9. See description for channel 0."]
    #[inline(always)]
    pub fn ch9_thrsel(&mut self) -> Ch9ThrselW<'_, ChanThrselSpec> {
        Ch9ThrselW::new(self, 9)
    }
    #[doc = "Bit 10 - Threshold select for channel 10. See description for channel 0."]
    #[inline(always)]
    pub fn ch10_thrsel(&mut self) -> Ch10ThrselW<'_, ChanThrselSpec> {
        Ch10ThrselW::new(self, 10)
    }
    #[doc = "Bit 11 - Threshold select for channel 11. See description for channel 0."]
    #[inline(always)]
    pub fn ch11_thrsel(&mut self) -> Ch11ThrselW<'_, ChanThrselSpec> {
        Ch11ThrselW::new(self, 11)
    }
}
#[doc = "ADC Channel-Threshold Select register. Specifies which set of threshold compare registers are to be used for each channel\n\nYou can [`read`](crate::Reg::read) this register and get [`chan_thrsel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chan_thrsel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChanThrselSpec;
impl crate::RegisterSpec for ChanThrselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`chan_thrsel::R`](R) reader structure"]
impl crate::Readable for ChanThrselSpec {}
#[doc = "`write(|w| ..)` method takes [`chan_thrsel::W`](W) writer structure"]
impl crate::Writable for ChanThrselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CHAN_THRSEL to value 0"]
impl crate::Resettable for ChanThrselSpec {}
