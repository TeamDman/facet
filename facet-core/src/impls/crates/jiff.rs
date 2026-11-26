#![cfg(feature = "jiff")]

use alloc::string::String;
use core::fmt;
use core::str::FromStr;
use jiff::{
    Timestamp, ZonedDateTime,
    civil::{Date, DateTime, Time},
};

use crate::{
    Def, Facet, OxPtrConst, OxPtrUninit, ParseError, PtrConst, Shape, ShapeBuilder, TryFromOutcome,
    Type, UserType, VTableIndirect,
};

unsafe fn display<T: fmt::Display>(
    source: OxPtrConst,
    f: &mut fmt::Formatter<'_>,
) -> Option<fmt::Result> {
    Some(write!(f, "{}", unsafe { source.get::<T>() }))
}

unsafe fn partial_eq<T: PartialEq>(a: OxPtrConst, b: OxPtrConst) -> Option<bool> {
    Some(unsafe { a.get::<T>() == b.get::<T>() })
}

unsafe fn parse_into<T: FromStr>(input: &str, target: OxPtrUninit) -> Result<(), T::Err> {
    let parsed = input.parse::<T>()?;
    unsafe { target.put(parsed) };
    Ok(())
}

macro_rules! impl_jiff_scalar {
    ($ty:ty, $name:literal, $error:literal) => {
        unsafe impl Facet<'_> for $ty {
            const SHAPE: &'static Shape = &const {
                unsafe fn parse(
                    input: &str,
                    target: OxPtrUninit,
                ) -> Option<Result<(), ParseError>> {
                    Some(
                        unsafe { parse_into::<$ty>(input, target) }
                            .map_err(|_| ParseError::from_str($error)),
                    )
                }

                unsafe fn try_from(
                    target: OxPtrUninit,
                    src_shape: &'static Shape,
                    src: PtrConst,
                ) -> TryFromOutcome {
                    if src_shape.id != <String as Facet>::SHAPE.id {
                        return TryFromOutcome::Unsupported;
                    }

                    let input = unsafe { src.read::<String>() };
                    match unsafe { parse_into::<$ty>(&input, target) } {
                        Ok(()) => TryFromOutcome::Converted,
                        Err(_) => TryFromOutcome::Failed($error.into()),
                    }
                }

                const VTABLE: VTableIndirect = VTableIndirect {
                    display: Some(display::<$ty>),
                    parse: Some(parse),
                    try_from: Some(try_from),
                    partial_eq: Some(partial_eq::<$ty>),
                    ..VTableIndirect::EMPTY
                };

                ShapeBuilder::for_sized::<$ty>($name)
                    .module_path("jiff")
                    .ty(Type::User(UserType::Opaque))
                    .def(Def::Scalar)
                    .vtable_indirect(&VTABLE)
                    .build()
            };
        }
    };
}

impl_jiff_scalar!(
    ZonedDateTime,
    "ZonedDateTime",
    "could not parse time-zone aware instant of time"
);
impl_jiff_scalar!(Timestamp, "Timestamp", "could not parse timestamp");
impl_jiff_scalar!(DateTime, "DateTime", "could not parse civil datetime");
impl_jiff_scalar!(Date, "Date", "could not parse civil date");
impl_jiff_scalar!(Time, "Time", "could not parse civil time");

#[cfg(test)]
mod tests {
    use core::fmt;

    use jiff::{
        Timestamp,
        civil::{Date, DateTime, Time},
    };

    use crate::{Facet, PtrConst};

    #[test]
    #[cfg(not(miri))] // I don't think we can read time zones from miri, the test just fails
    fn parse_zoned() {
        use jiff::ZonedDateTime;

        facet_testhelpers::setup();

        let target = ZonedDateTime::SHAPE.allocate().unwrap();
        unsafe {
            ZonedDateTime::SHAPE
                .call_parse("2023-12-31T18:30:00+07:00[Asia/Ho_Chi_Minh]", target)
                .unwrap()
                .unwrap();
        }
        let odt: ZonedDateTime = unsafe { target.assume_init().read() };
        assert_eq!(
            odt,
            "2023-12-31T18:30:00+07:00[Asia/Ho_Chi_Minh]"
                .parse()
                .unwrap()
        );

        {
            struct DisplayWrapper(PtrConst);

            impl fmt::Display for DisplayWrapper {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    unsafe { ZonedDateTime::SHAPE.call_display(self.0, f).unwrap() }
                }
            }

            let s = format!(
                "{}",
                DisplayWrapper(PtrConst::new(&odt as *const ZonedDateTime))
            );
            assert_eq!(s, "2023-12-31T18:30:00+07:00[Asia/Ho_Chi_Minh]");
        }

        // Deallocate the heap allocation to avoid memory leaks under Miri
        unsafe {
            ZonedDateTime::SHAPE.deallocate_uninit(target).unwrap();
        }
    }

    #[test]
    fn parse_timestamp() {
        facet_testhelpers::setup();

        let target = Timestamp::SHAPE.allocate().unwrap();
        unsafe {
            Timestamp::SHAPE
                .call_parse("2024-06-19T15:22:45Z", target)
                .unwrap()
                .unwrap();
        }
        let odt: Timestamp = unsafe { target.assume_init().read() };
        assert_eq!(odt, "2024-06-19T15:22:45Z".parse().unwrap());

        {
            struct DisplayWrapper(PtrConst);

            impl fmt::Display for DisplayWrapper {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    unsafe { Timestamp::SHAPE.call_display(self.0, f).unwrap() }
                }
            }

            let s = format!(
                "{}",
                DisplayWrapper(PtrConst::new(&odt as *const Timestamp))
            );
            assert_eq!(s, "2024-06-19T15:22:45Z");
        }

        // Deallocate the heap allocation to avoid memory leaks under Miri
        unsafe {
            Timestamp::SHAPE.deallocate_uninit(target).unwrap();
        }
    }

    #[test]
    fn parse_datetime() {
        facet_testhelpers::setup();

        let target = DateTime::SHAPE.allocate().unwrap();
        unsafe {
            DateTime::SHAPE
                .call_parse("2024-06-19T15:22:45", target)
                .unwrap()
                .unwrap();
        }
        let odt: DateTime = unsafe { target.assume_init().read() };
        assert_eq!(odt, "2024-06-19T15:22:45".parse().unwrap());

        {
            struct DisplayWrapper(PtrConst);

            impl fmt::Display for DisplayWrapper {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    unsafe { DateTime::SHAPE.call_display(self.0, f).unwrap() }
                }
            }

            let s = format!("{}", DisplayWrapper(PtrConst::new(&odt as *const DateTime)));
            assert_eq!(s, "2024-06-19T15:22:45");
        }

        // Deallocate the heap allocation to avoid memory leaks under Miri
        unsafe {
            DateTime::SHAPE.deallocate_uninit(target).unwrap();
        }
    }

    #[test]
    fn parse_date() {
        facet_testhelpers::setup();

        let target = Date::SHAPE.allocate().unwrap();
        unsafe {
            Date::SHAPE
                .call_parse("2024-06-19", target)
                .unwrap()
                .unwrap();
        }
        let date: Date = unsafe { target.assume_init().read() };
        assert_eq!(date, "2024-06-19".parse().unwrap());

        {
            struct DisplayWrapper(PtrConst);

            impl fmt::Display for DisplayWrapper {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    unsafe { Date::SHAPE.call_display(self.0, f).unwrap() }
                }
            }

            let s = format!("{}", DisplayWrapper(PtrConst::new(&date as *const Date)));
            assert_eq!(s, "2024-06-19");
        }

        // Deallocate the heap allocation to avoid memory leaks under Miri
        unsafe {
            Date::SHAPE.deallocate_uninit(target).unwrap();
        }
    }

    #[test]
    fn parse_time() {
        facet_testhelpers::setup();

        let target = Time::SHAPE.allocate().unwrap();
        unsafe {
            Time::SHAPE.call_parse("15:22:45", target).unwrap().unwrap();
        }
        let time: Time = unsafe { target.assume_init().read() };
        assert_eq!(time, "15:22:45".parse().unwrap());

        {
            struct DisplayWrapper(PtrConst);

            impl fmt::Display for DisplayWrapper {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    unsafe { Time::SHAPE.call_display(self.0, f).unwrap() }
                }
            }

            let s = format!("{}", DisplayWrapper(PtrConst::new(&time as *const Time)));
            assert_eq!(s, "15:22:45");
        }

        // Deallocate the heap allocation to avoid memory leaks under Miri
        unsafe {
            Time::SHAPE.deallocate_uninit(target).unwrap();
        }
    }
}
