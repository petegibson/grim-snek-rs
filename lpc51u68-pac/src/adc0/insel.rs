#[doc = "Register `INSEL` reader"]
pub type R = crate::R<InselSpec>;
#[doc = "Register `INSEL` writer"]
pub type W = crate::W<InselSpec>;
#[doc = "Selects the input source for channel 0. All other values are reserved.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: ADC0_IN0 function."]
    Adc0In0 = 0,
    #[doc = "3: Internal temperature sensor."]
    TemperatureSensor = 3,
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u8;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - Selects the input source for channel 0. All other values are reserved."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            0 => Some(Sel::Adc0In0),
            3 => Some(Sel::TemperatureSensor),
            _ => None,
        }
    }
    #[doc = "ADC0_IN0 function."]
    #[inline(always)]
    pub fn is_adc0_in0(&self) -> bool {
        *self == Sel::Adc0In0
    }
    #[doc = "Internal temperature sensor."]
    #[inline(always)]
    pub fn is_temperature_sensor(&self) -> bool {
        *self == Sel::TemperatureSensor
    }
}
#[doc = "Field `SEL` writer - Selects the input source for channel 0. All other values are reserved."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 2, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "ADC0_IN0 function."]
    #[inline(always)]
    pub fn adc0_in0(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Adc0In0)
    }
    #[doc = "Internal temperature sensor."]
    #[inline(always)]
    pub fn temperature_sensor(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::TemperatureSensor)
    }
}
impl R {
    #[doc = "Bits 0:1 - Selects the input source for channel 0. All other values are reserved."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Selects the input source for channel 0. All other values are reserved."]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, InselSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Input Select. Allows selection of the temperature sensor as an alternate input to ADC channel 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`insel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`insel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InselSpec;
impl crate::RegisterSpec for InselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`insel::R`](R) reader structure"]
impl crate::Readable for InselSpec {}
#[doc = "`write(|w| ..)` method takes [`insel::W`](W) writer structure"]
impl crate::Writable for InselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INSEL to value 0"]
impl crate::Resettable for InselSpec {}
