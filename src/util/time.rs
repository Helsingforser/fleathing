use std::str::FromStr;

use color_eyre::Result;
use color_eyre::eyre::{Context, eyre};
use jiff::civil::{Date, DateTime};
use jiff::fmt::strtime;
use jiff::tz::TimeZone;
use jiff::{Span, ZonedDateTime};

pub fn parse(time: &str) -> Result<ZonedDateTime> {
	// RFC-9557:
	// 2020-08-21T02:21:58-04[America/New_York]
	if let Ok(ts) = ZonedDateTime::from_str(time) {
		return Ok(ts);
	}

	// ISO-8601 and Jiff Friendly:
	// P3dT4h59m
	// 3d 4h 59m
	if let Ok(dt) = Span::from_str(time) {
		return ZonedDateTime::now()
			.checked_sub(dt)
			.context("given time is outside of computable range");
	}

	// Date & time:
	// 2020-08-21T02:21:58
	if let Ok(ts) = DateTime::from_str(time) {
		return ts
			.to_zoned_datetime(TimeZone::UTC)
			.context("given time is outside of computable range");
	}

	// Date only:
	// 2020-08-21
	if let Ok(ts) = Date::from_str(time) {
		return ts
			.to_zoned_datetime(TimeZone::UTC) // TODO: Is this midnight?
			.context("given time is outside of computable range");
	}

	// Unix epoch
	if let Ok(ts) = strtime::parse("%s", time)
        // Uses [Etc/Unknown], which is UTC:
		&& let Ok(ts) = ts.to_zoned_datetime()
	{
		return Ok(ts);
	}

	Err(eyre!(
		r#"given time does not match any understood format, try e.g.:
- "1w 2d 5h" (a span of time)
- "1426118400" (unix epoch in seconds)
- "2015-03-12T00:00:00" (UTC)
- "2015-03-12T00:00:00+00:00[Europe/London]" (RFC 9557)
See the exact formats available at:
- https://docs.rs/jiff/1.0.3/jiff/fmt/friendly/
- https://docs.rs/jiff/1.0.3/jiff/fmt/temporal/ (Date, DateTime, Timestamp, ZonedDateTime)
Timestamps are assumed to be UTC unless specified
        "#
	))
}
