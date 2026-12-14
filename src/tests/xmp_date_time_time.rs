// Copyright 2023 Adobe. All rights reserved.
// This file is licensed to you under the Apache License,
// Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)
// or the MIT license (http://opensource.org/licenses/MIT),
// at your option.

// Unless required by applicable law or agreed to in writing,
// this software is distributed on an "AS IS" BASIS, WITHOUT
// WARRANTIES OR REPRESENTATIONS OF ANY KIND, either express or
// implied. See the LICENSE-MIT and LICENSE-APACHE files for the
// specific language governing permissions and limitations under
// each license.

mod from_date_time {
    use time::{Month, OffsetDateTime};

    use crate::{DateTimeConvertError, XmpDate, XmpDateTime, XmpTime, XmpTimeZone};

    #[test]
    fn happy_path() {
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 3,
                day: 18,
            }),
            time: Some(XmpTime {
                hour: 11,
                minute: 20,
                second: 41,
                nanosecond: 123_456_789,
                time_zone: Some(XmpTimeZone {
                    hour: -7,
                    minute: 0,
                }),
            }),
        };

        let odt: OffsetDateTime = dt.try_into().unwrap();

        assert_eq!(odt.year(), 2023);
        assert_eq!(odt.month(), Month::March);
        assert_eq!(odt.day(), 18);

        assert_eq!(odt.hour(), 11);
        assert_eq!(odt.minute(), 20);
        assert_eq!(odt.second(), 41);
        assert_eq!(odt.nanosecond(), 123_456_789);

        assert_eq!(odt.offset().whole_seconds(), -7 * 3600);
    }

    #[test]
    fn negative_partial_hour_time_zone() {
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 3,
                day: 18,
            }),
            time: Some(XmpTime {
                hour: 11,
                minute: 20,
                second: 41,
                nanosecond: 0,
                time_zone: Some(XmpTimeZone {
                    hour: -3,
                    minute: -30,
                }),
            }),
        };

        let odt: OffsetDateTime = dt.try_into().unwrap();
        assert_eq!(odt.offset().whole_seconds(), -(3 * 3600 + 30 * 60));
    }

    #[test]
    fn negative_partial_hour_time_zone_with_unsigned_minute() {
        // A minute whose sign differs from the hour takes the sign of the
        // hour.
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 3,
                day: 18,
            }),
            time: Some(XmpTime {
                hour: 11,
                minute: 20,
                second: 41,
                nanosecond: 0,
                time_zone: Some(XmpTimeZone {
                    hour: -3,
                    minute: 30,
                }),
            }),
        };

        let odt: OffsetDateTime = dt.try_into().unwrap();
        assert_eq!(odt.offset().whole_seconds(), -(3 * 3600 + 30 * 60));
    }

    #[test]
    fn error_invalid_time_zone_minute() {
        for minute in [-60, 60] {
            let dt = XmpDateTime {
                date: Some(XmpDate {
                    year: 2023,
                    month: 3,
                    day: 18,
                }),
                time: Some(XmpTime {
                    hour: 11,
                    minute: 20,
                    second: 41,
                    nanosecond: 0,
                    time_zone: Some(XmpTimeZone { hour: 0, minute }),
                }),
            };

            assert_eq!(
                <XmpDateTime as TryInto<OffsetDateTime>>::try_into(dt).unwrap_err(),
                DateTimeConvertError::InvalidTimeZone
            );
        }
    }

    #[test]
    fn error_no_date() {
        let dt = XmpDateTime {
            date: None,
            time: Some(XmpTime {
                hour: 11,
                minute: 20,
                second: 41,
                nanosecond: 123_456_789,
                time_zone: Some(XmpTimeZone {
                    hour: -7,
                    minute: 0,
                }),
            }),
        };

        assert_eq!(
            <XmpDateTime as TryInto<OffsetDateTime>>::try_into(dt).unwrap_err(),
            DateTimeConvertError::NoDate
        );
    }

    #[test]
    fn error_no_time() {
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 3,
                day: 18,
            }),
            time: None,
        };

        assert_eq!(
            <XmpDateTime as TryInto<OffsetDateTime>>::try_into(dt).unwrap_err(),
            DateTimeConvertError::NoTime
        );
    }

    #[test]
    fn error_no_time_zone() {
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 3,
                day: 18,
            }),
            time: Some(XmpTime {
                hour: 11,
                minute: 20,
                second: 41,
                nanosecond: 123_456_789,
                time_zone: None,
            }),
        };

        assert_eq!(
            <XmpDateTime as TryInto<OffsetDateTime>>::try_into(dt).unwrap_err(),
            DateTimeConvertError::NoTimeZone
        );
    }

    #[test]
    fn error_invalid_date() {
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 2,
                day: 30,
            }),
            time: Some(XmpTime {
                hour: 11,
                minute: 20,
                second: 41,
                nanosecond: 0,
                time_zone: Some(XmpTimeZone { hour: 0, minute: 0 }),
            }),
        };

        assert_eq!(
            <XmpDateTime as TryInto<OffsetDateTime>>::try_into(dt).unwrap_err(),
            DateTimeConvertError::InvalidDate
        );
    }

    #[test]
    fn error_invalid_month() {
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 13,
                day: 1,
            }),
            time: Some(XmpTime {
                hour: 11,
                minute: 20,
                second: 41,
                nanosecond: 0,
                time_zone: Some(XmpTimeZone { hour: 0, minute: 0 }),
            }),
        };

        assert_eq!(
            <XmpDateTime as TryInto<OffsetDateTime>>::try_into(dt).unwrap_err(),
            DateTimeConvertError::InvalidDate
        );
    }

    #[test]
    fn error_invalid_time() {
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 3,
                day: 18,
            }),
            time: Some(XmpTime {
                hour: 27,
                minute: 20,
                second: 41,
                nanosecond: 123_456_789,
                time_zone: Some(XmpTimeZone {
                    hour: -7,
                    minute: 0,
                }),
            }),
        };

        assert_eq!(
            <XmpDateTime as TryInto<OffsetDateTime>>::try_into(dt).unwrap_err(),
            DateTimeConvertError::InvalidTime
        );
    }

    #[test]
    fn error_invalid_time_zone() {
        let dt = XmpDateTime {
            date: Some(XmpDate {
                year: 2023,
                month: 3,
                day: 18,
            }),
            time: Some(XmpTime {
                hour: 1,
                minute: 20,
                second: 41,
                nanosecond: 123_456_789,
                time_zone: Some(XmpTimeZone {
                    hour: -25,
                    minute: 0,
                }),
            }),
        };

        assert_eq!(
            <XmpDateTime as TryInto<OffsetDateTime>>::try_into(dt).unwrap_err(),
            DateTimeConvertError::InvalidTimeZone
        );
    }
}

mod to_date_time {
    use time::{Date, Month, OffsetDateTime, Time, UtcOffset};

    use crate::{XmpDate, XmpDateTime, XmpTime, XmpTimeZone};

    fn make(offset: UtcOffset) -> OffsetDateTime {
        OffsetDateTime::new_in_offset(
            Date::from_calendar_date(2023, Month::March, 18).unwrap(),
            Time::from_hms_nano(13, 42, 21, 987_654_321).unwrap(),
            offset,
        )
    }

    #[test]
    fn happy_path() {
        let dt: XmpDateTime = make(UtcOffset::from_hms(-6, 0, 0).unwrap()).into();

        assert_eq!(
            dt,
            XmpDateTime {
                date: Some(XmpDate {
                    year: 2023,
                    month: 3,
                    day: 18,
                }),
                time: Some(XmpTime {
                    hour: 13,
                    minute: 42,
                    second: 21,
                    nanosecond: 987_654_321,
                    time_zone: Some(XmpTimeZone {
                        hour: -6,
                        minute: 0,
                    })
                }),
            }
        );
    }

    #[test]
    fn negative_partial_hour_time_zone() {
        let dt: XmpDateTime = make(UtcOffset::from_hms(-9, -30, 0).unwrap()).into();

        assert_eq!(
            dt.time.unwrap().time_zone,
            Some(XmpTimeZone {
                hour: -9,
                minute: -30,
            })
        );
    }

    #[test]
    fn negative_time_zone_within_an_hour_of_utc() {
        let odt = make(UtcOffset::from_hms(0, -30, 0).unwrap());
        let dt: XmpDateTime = odt.into();

        assert_eq!(
            dt.time.as_ref().unwrap().time_zone,
            Some(XmpTimeZone {
                hour: 0,
                minute: -30,
            })
        );

        let odt2: OffsetDateTime = dt.try_into().unwrap();
        assert_eq!(odt, odt2);
        assert_eq!(odt2.offset().whole_seconds(), -30 * 60);
    }

    #[test]
    fn round_trip() {
        let odt = make(UtcOffset::from_hms(5, 45, 0).unwrap());
        let dt: XmpDateTime = odt.into();
        let odt2: OffsetDateTime = dt.try_into().unwrap();
        assert_eq!(odt, odt2);
    }
}
