![Laravel Rust Brazil Holidays](banners/laravel-rust-brazil-holidays.png)

# Laravel Rust Brazil Holidays

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-brazil-holidays?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-brazil-holidays/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-brazil-holidays/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-brazil-holidays/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-brazil-holidays?style=flat-square)](LICENSE.md)

Brazilian national holidays and business-day math for [Laravel for Rust](https://laravel.com/rust).
Rust port of [jeffersongoncalves/laravel-brazil-holidays](https://github.com/jeffersongoncalves/laravel-brazil-holidays).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-brazil-holidays = { git = "https://github.com/jeffersongoncalves/laravel-rust-brazil-holidays" }
```

Register the provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_brazil_holidays::BrazilHolidaysServiceProvider);
    })
```

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `BRAZIL_HOLIDAYS_INCLUDE_OPTIONAL` | `false` | Treat federal "pontos facultativos" (Carnival Monday/Tuesday, Corpus Christi) as holidays |

Extra state or municipal holidays go in the application's config:

```rust
use laravel_rust_brazil_holidays::BrazilHolidaysConfig;

Application::configure()
    .with_config(|config, _| {
        config
            .section_mut::<BrazilHolidaysConfig>()
            .extra
            .push((9, 20, "Revolução Farroupilha".into())); // (month, day, name)
    })
```

## Usage

```rust
use laravel::container::Inject;
use laravel::time::civil::date;
use laravel_rust_brazil_holidays::BrazilHolidays;

async fn deadline(holidays: Inject<BrazilHolidays>) -> String {
    holidays.is_holiday(date(2026, 11, 20));             // true (Consciência Negra, from 2024 on)
    holidays.is_business_day(date(2026, 10, 12));        // false (Nossa Senhora Aparecida)
    holidays.for_year(2026);                             // BTreeMap<Date, String>, sorted
    holidays.add_business_days(date(2026, 10, 9), 1).to_string() // "2026-10-13"
}
```

`add_business_days` accepts negative values to go backwards. `laravel_rust_brazil_holidays::easter(year)` returns Easter Sunday.

The service also works without the framework: `BrazilHolidays::new(BrazilHolidaysConfig { .. })`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
