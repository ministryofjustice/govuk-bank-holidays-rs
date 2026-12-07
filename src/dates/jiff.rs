use jiff::ToSpan;

use crate::{Error, PlainDate, Weekday};

/// [PlainDate] implementation using the `jiff::civil::Date` naive date type.
pub(crate) type DateImpl = jiff::civil::Date;

impl PlainDate for DateImpl {
    fn try_from_components(year: i32, month: u8, day: u8) -> Result<Self, Error> {
        jiff::civil::Date::new(
            year.try_into().map_err(|_| Error::InvalidDate)?,
            month.try_into().map_err(|_| Error::InvalidDate)?,
            day.try_into().map_err(|_| Error::InvalidDate)?,
        )
            .map_err(|_| Error::InvalidDate)
    }

    #[inline]
    fn year(&self) -> i32 {
        jiff::civil::Date::year(*self) as i32
    }

    #[inline]
    fn month(&self) -> u8 {
        jiff::civil::Date::month(*self) as u8
    }

    #[inline]
    fn day(&self) -> u8 {
        jiff::civil::Date::day(*self) as u8
    }

    fn weekday(&self) -> Weekday {
        match jiff::civil::Date::weekday(*self) {
            jiff::civil::Weekday::Monday => Weekday::Monday,
            jiff::civil::Weekday::Tuesday => Weekday::Tuesday,
            jiff::civil::Weekday::Wednesday => Weekday::Wednesday,
            jiff::civil::Weekday::Thursday => Weekday::Thursday,
            jiff::civil::Weekday::Friday => Weekday::Friday,
            jiff::civil::Weekday::Saturday => Weekday::Saturday,
            jiff::civil::Weekday::Sunday => Weekday::Sunday,
        }
    }

    fn previous_day(&self) -> Self {
        *self - 1.day()
    }

    fn next_day(&self) -> Self {
        *self + 1.day()
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Deref;

    use super::*;
    use crate::dates::DateWrapper;
    use crate::dates::tests::{check_plain_date_impl, check_wrapped_date};

    #[test]
    fn test_impl() {
        // natively constructed jiff::civil::Date
        let date = DateImpl::new(2024, 2, 29)
            .expect("date should be valid");
        check_plain_date_impl(&date);

        // jiff::civil::Date constructed via PlainDate trait
        let date = DateImpl::try_from_components(2024, 2, 29)
            .expect("date should be valid");
        check_plain_date_impl(&date);

        // via private newtype wrapper
        let date: DateWrapper<DateImpl> = date.into();
        check_plain_date_impl(date.deref());
        check_plain_date_impl(&date.0);
    }

    #[test]
    fn test_serde() {
        let today = jiff::ZonedDateTime::now().date();
        let today = DateWrapper(today);
        check_wrapped_date(today);
    }
}
