#[doc = "Register `PIO024` reader"]
pub type R = crate::R<Pio024Spec>;
#[doc = "Register `PIO024` writer"]
pub type W = crate::W<Pio024Spec>;
#[doc = "Selects pin function.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Func {
    #[doc = "0: Alternative connection 0."]
    Alt0 = 0,
    #[doc = "1: Alternative connection 1."]
    Alt1 = 1,
    #[doc = "2: Alternative connection 2."]
    Alt2 = 2,
    #[doc = "3: Alternative connection 3."]
    Alt3 = 3,
    #[doc = "4: Alternative connection 4."]
    Alt4 = 4,
    #[doc = "5: Alternative connection 5."]
    Alt5 = 5,
    #[doc = "6: Alternative connection 6."]
    Alt6 = 6,
    #[doc = "7: Alternative connection 7."]
    Alt7 = 7,
}
impl From<Func> for u8 {
    #[inline(always)]
    fn from(variant: Func) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Func {
    type Ux = u8;
}
impl crate::IsEnum for Func {}
#[doc = "Field `FUNC` reader - Selects pin function."]
pub type FuncR = crate::FieldReader<Func>;
impl FuncR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Func {
        match self.bits {
            0 => Func::Alt0,
            1 => Func::Alt1,
            2 => Func::Alt2,
            3 => Func::Alt3,
            4 => Func::Alt4,
            5 => Func::Alt5,
            6 => Func::Alt6,
            7 => Func::Alt7,
            _ => unreachable!(),
        }
    }
    #[doc = "Alternative connection 0."]
    #[inline(always)]
    pub fn is_alt0(&self) -> bool {
        *self == Func::Alt0
    }
    #[doc = "Alternative connection 1."]
    #[inline(always)]
    pub fn is_alt1(&self) -> bool {
        *self == Func::Alt1
    }
    #[doc = "Alternative connection 2."]
    #[inline(always)]
    pub fn is_alt2(&self) -> bool {
        *self == Func::Alt2
    }
    #[doc = "Alternative connection 3."]
    #[inline(always)]
    pub fn is_alt3(&self) -> bool {
        *self == Func::Alt3
    }
    #[doc = "Alternative connection 4."]
    #[inline(always)]
    pub fn is_alt4(&self) -> bool {
        *self == Func::Alt4
    }
    #[doc = "Alternative connection 5."]
    #[inline(always)]
    pub fn is_alt5(&self) -> bool {
        *self == Func::Alt5
    }
    #[doc = "Alternative connection 6."]
    #[inline(always)]
    pub fn is_alt6(&self) -> bool {
        *self == Func::Alt6
    }
    #[doc = "Alternative connection 7."]
    #[inline(always)]
    pub fn is_alt7(&self) -> bool {
        *self == Func::Alt7
    }
}
#[doc = "Field `FUNC` writer - Selects pin function."]
pub type FuncW<'a, REG> = crate::FieldWriter<'a, REG, 3, Func, crate::Safe>;
impl<'a, REG> FuncW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Alternative connection 0."]
    #[inline(always)]
    pub fn alt0(self) -> &'a mut crate::W<REG> {
        self.variant(Func::Alt0)
    }
    #[doc = "Alternative connection 1."]
    #[inline(always)]
    pub fn alt1(self) -> &'a mut crate::W<REG> {
        self.variant(Func::Alt1)
    }
    #[doc = "Alternative connection 2."]
    #[inline(always)]
    pub fn alt2(self) -> &'a mut crate::W<REG> {
        self.variant(Func::Alt2)
    }
    #[doc = "Alternative connection 3."]
    #[inline(always)]
    pub fn alt3(self) -> &'a mut crate::W<REG> {
        self.variant(Func::Alt3)
    }
    #[doc = "Alternative connection 4."]
    #[inline(always)]
    pub fn alt4(self) -> &'a mut crate::W<REG> {
        self.variant(Func::Alt4)
    }
    #[doc = "Alternative connection 5."]
    #[inline(always)]
    pub fn alt5(self) -> &'a mut crate::W<REG> {
        self.variant(Func::Alt5)
    }
    #[doc = "Alternative connection 6."]
    #[inline(always)]
    pub fn alt6(self) -> &'a mut crate::W<REG> {
        self.variant(Func::Alt6)
    }
    #[doc = "Alternative connection 7."]
    #[inline(always)]
    pub fn alt7(self) -> &'a mut crate::W<REG> {
        self.variant(Func::Alt7)
    }
}
#[doc = "Controls slew rate of I2C pin.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2cslew {
    #[doc = "0: I2C mode."]
    I2cMode = 0,
    #[doc = "1: GPIO mode."]
    GpioMode = 1,
}
impl From<I2cslew> for bool {
    #[inline(always)]
    fn from(variant: I2cslew) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `I2CSLEW` reader - Controls slew rate of I2C pin."]
pub type I2cslewR = crate::BitReader<I2cslew>;
impl I2cslewR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2cslew {
        match self.bits {
            false => I2cslew::I2cMode,
            true => I2cslew::GpioMode,
        }
    }
    #[doc = "I2C mode."]
    #[inline(always)]
    pub fn is_i2c_mode(&self) -> bool {
        *self == I2cslew::I2cMode
    }
    #[doc = "GPIO mode."]
    #[inline(always)]
    pub fn is_gpio_mode(&self) -> bool {
        *self == I2cslew::GpioMode
    }
}
#[doc = "Field `I2CSLEW` writer - Controls slew rate of I2C pin."]
pub type I2cslewW<'a, REG> = crate::BitWriter<'a, REG, I2cslew>;
impl<'a, REG> I2cslewW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "I2C mode."]
    #[inline(always)]
    pub fn i2c_mode(self) -> &'a mut crate::W<REG> {
        self.variant(I2cslew::I2cMode)
    }
    #[doc = "GPIO mode."]
    #[inline(always)]
    pub fn gpio_mode(self) -> &'a mut crate::W<REG> {
        self.variant(I2cslew::GpioMode)
    }
}
#[doc = "Input polarity.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invert {
    #[doc = "0: Disabled. Input function is not inverted."]
    Disabled = 0,
    #[doc = "1: Enabled. Input is function inverted."]
    Enabled = 1,
}
impl From<Invert> for bool {
    #[inline(always)]
    fn from(variant: Invert) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INVERT` reader - Input polarity."]
pub type InvertR = crate::BitReader<Invert>;
impl InvertR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Invert {
        match self.bits {
            false => Invert::Disabled,
            true => Invert::Enabled,
        }
    }
    #[doc = "Disabled. Input function is not inverted."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Invert::Disabled
    }
    #[doc = "Enabled. Input is function inverted."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Invert::Enabled
    }
}
#[doc = "Field `INVERT` writer - Input polarity."]
pub type InvertW<'a, REG> = crate::BitWriter<'a, REG, Invert>;
impl<'a, REG> InvertW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disabled. Input function is not inverted."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Invert::Disabled)
    }
    #[doc = "Enabled. Input is function inverted."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Invert::Enabled)
    }
}
#[doc = "Select Analog/Digital mode.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Digimode {
    #[doc = "0: Analog mode."]
    Analog = 0,
    #[doc = "1: Digital mode."]
    Digital = 1,
}
impl From<Digimode> for bool {
    #[inline(always)]
    fn from(variant: Digimode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIGIMODE` reader - Select Analog/Digital mode."]
pub type DigimodeR = crate::BitReader<Digimode>;
impl DigimodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Digimode {
        match self.bits {
            false => Digimode::Analog,
            true => Digimode::Digital,
        }
    }
    #[doc = "Analog mode."]
    #[inline(always)]
    pub fn is_analog(&self) -> bool {
        *self == Digimode::Analog
    }
    #[doc = "Digital mode."]
    #[inline(always)]
    pub fn is_digital(&self) -> bool {
        *self == Digimode::Digital
    }
}
#[doc = "Field `DIGIMODE` writer - Select Analog/Digital mode."]
pub type DigimodeW<'a, REG> = crate::BitWriter<'a, REG, Digimode>;
impl<'a, REG> DigimodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Analog mode."]
    #[inline(always)]
    pub fn analog(self) -> &'a mut crate::W<REG> {
        self.variant(Digimode::Analog)
    }
    #[doc = "Digital mode."]
    #[inline(always)]
    pub fn digital(self) -> &'a mut crate::W<REG> {
        self.variant(Digimode::Digital)
    }
}
#[doc = "Controls input glitch filter.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filteroff {
    #[doc = "0: Filter enabled. Noise pulses below approximately 10 ns are filtered out."]
    Enabled = 0,
    #[doc = "1: Filter disabled. No input filtering is done."]
    Disabled = 1,
}
impl From<Filteroff> for bool {
    #[inline(always)]
    fn from(variant: Filteroff) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FILTEROFF` reader - Controls input glitch filter."]
pub type FilteroffR = crate::BitReader<Filteroff>;
impl FilteroffR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Filteroff {
        match self.bits {
            false => Filteroff::Enabled,
            true => Filteroff::Disabled,
        }
    }
    #[doc = "Filter enabled. Noise pulses below approximately 10 ns are filtered out."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Filteroff::Enabled
    }
    #[doc = "Filter disabled. No input filtering is done."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Filteroff::Disabled
    }
}
#[doc = "Field `FILTEROFF` writer - Controls input glitch filter."]
pub type FilteroffW<'a, REG> = crate::BitWriter<'a, REG, Filteroff>;
impl<'a, REG> FilteroffW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Filter enabled. Noise pulses below approximately 10 ns are filtered out."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Filteroff::Enabled)
    }
    #[doc = "Filter disabled. No input filtering is done."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Filteroff::Disabled)
    }
}
#[doc = "Controls the current sink capability of the pin.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2cdrive {
    #[doc = "0: Low drive. Output drive sink is 4 mA. This is sufficient for standard and fast mode I2C."]
    Low = 0,
    #[doc = "1: High drive. Output drive sink is 20 mA. This is needed for Fast Mode Plus I 2C. Refer to the appropriate specific device data sheet for details."]
    High = 1,
}
impl From<I2cdrive> for bool {
    #[inline(always)]
    fn from(variant: I2cdrive) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `I2CDRIVE` reader - Controls the current sink capability of the pin."]
pub type I2cdriveR = crate::BitReader<I2cdrive>;
impl I2cdriveR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2cdrive {
        match self.bits {
            false => I2cdrive::Low,
            true => I2cdrive::High,
        }
    }
    #[doc = "Low drive. Output drive sink is 4 mA. This is sufficient for standard and fast mode I2C."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == I2cdrive::Low
    }
    #[doc = "High drive. Output drive sink is 20 mA. This is needed for Fast Mode Plus I 2C. Refer to the appropriate specific device data sheet for details."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == I2cdrive::High
    }
}
#[doc = "Field `I2CDRIVE` writer - Controls the current sink capability of the pin."]
pub type I2cdriveW<'a, REG> = crate::BitWriter<'a, REG, I2cdrive>;
impl<'a, REG> I2cdriveW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Low drive. Output drive sink is 4 mA. This is sufficient for standard and fast mode I2C."]
    #[inline(always)]
    pub fn low(self) -> &'a mut crate::W<REG> {
        self.variant(I2cdrive::Low)
    }
    #[doc = "High drive. Output drive sink is 20 mA. This is needed for Fast Mode Plus I 2C. Refer to the appropriate specific device data sheet for details."]
    #[inline(always)]
    pub fn high(self) -> &'a mut crate::W<REG> {
        self.variant(I2cdrive::High)
    }
}
#[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2cfilter {
    #[doc = "0: Enabled. I2C 50 ns glitch filter enabled."]
    Enabled = 0,
    #[doc = "1: Disabled. I2C 50 ns glitch filter disabled."]
    Disabled = 1,
}
impl From<I2cfilter> for bool {
    #[inline(always)]
    fn from(variant: I2cfilter) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `I2CFILTER` reader - Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
pub type I2cfilterR = crate::BitReader<I2cfilter>;
impl I2cfilterR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2cfilter {
        match self.bits {
            false => I2cfilter::Enabled,
            true => I2cfilter::Disabled,
        }
    }
    #[doc = "Enabled. I2C 50 ns glitch filter enabled."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == I2cfilter::Enabled
    }
    #[doc = "Disabled. I2C 50 ns glitch filter disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == I2cfilter::Disabled
    }
}
#[doc = "Field `I2CFILTER` writer - Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
pub type I2cfilterW<'a, REG> = crate::BitWriter<'a, REG, I2cfilter>;
impl<'a, REG> I2cfilterW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enabled. I2C 50 ns glitch filter enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(I2cfilter::Enabled)
    }
    #[doc = "Disabled. I2C 50 ns glitch filter disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(I2cfilter::Disabled)
    }
}
impl R {
    #[doc = "Bits 0:2 - Selects pin function."]
    #[inline(always)]
    pub fn func(&self) -> FuncR {
        FuncR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 5 - Controls slew rate of I2C pin."]
    #[inline(always)]
    pub fn i2cslew(&self) -> I2cslewR {
        I2cslewR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Input polarity."]
    #[inline(always)]
    pub fn invert(&self) -> InvertR {
        InvertR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Select Analog/Digital mode."]
    #[inline(always)]
    pub fn digimode(&self) -> DigimodeR {
        DigimodeR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Controls input glitch filter."]
    #[inline(always)]
    pub fn filteroff(&self) -> FilteroffR {
        FilteroffR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Controls the current sink capability of the pin."]
    #[inline(always)]
    pub fn i2cdrive(&self) -> I2cdriveR {
        I2cdriveR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[inline(always)]
    pub fn i2cfilter(&self) -> I2cfilterR {
        I2cfilterR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - Selects pin function."]
    #[inline(always)]
    pub fn func(&mut self) -> FuncW<'_, Pio024Spec> {
        FuncW::new(self, 0)
    }
    #[doc = "Bit 5 - Controls slew rate of I2C pin."]
    #[inline(always)]
    pub fn i2cslew(&mut self) -> I2cslewW<'_, Pio024Spec> {
        I2cslewW::new(self, 5)
    }
    #[doc = "Bit 6 - Input polarity."]
    #[inline(always)]
    pub fn invert(&mut self) -> InvertW<'_, Pio024Spec> {
        InvertW::new(self, 6)
    }
    #[doc = "Bit 7 - Select Analog/Digital mode."]
    #[inline(always)]
    pub fn digimode(&mut self) -> DigimodeW<'_, Pio024Spec> {
        DigimodeW::new(self, 7)
    }
    #[doc = "Bit 8 - Controls input glitch filter."]
    #[inline(always)]
    pub fn filteroff(&mut self) -> FilteroffW<'_, Pio024Spec> {
        FilteroffW::new(self, 8)
    }
    #[doc = "Bit 9 - Controls the current sink capability of the pin."]
    #[inline(always)]
    pub fn i2cdrive(&mut self) -> I2cdriveW<'_, Pio024Spec> {
        I2cdriveW::new(self, 9)
    }
    #[doc = "Bit 10 - Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[inline(always)]
    pub fn i2cfilter(&mut self) -> I2cfilterW<'_, Pio024Spec> {
        I2cfilterW::new(self, 10)
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_24\n\nYou can [`read`](crate::Reg::read) this register and get [`pio024::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio024::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pio024Spec;
impl crate::RegisterSpec for Pio024Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pio024::R`](R) reader structure"]
impl crate::Readable for Pio024Spec {}
#[doc = "`write(|w| ..)` method takes [`pio024::W`](W) writer structure"]
impl crate::Writable for Pio024Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PIO024 to value 0x01a0"]
impl crate::Resettable for Pio024Spec {
    const RESET_VALUE: u32 = 0x01a0;
}
