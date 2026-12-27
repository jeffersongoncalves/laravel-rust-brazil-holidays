use laravel::Application;
use laravel::config::Env;
use laravel::time::civil::date;
use laravel_rust_brazil_holidays::{
    BrazilHolidays, BrazilHolidaysConfig, BrazilHolidaysServiceProvider, easter,
};

#[test]
fn computes_easter() {
    for (year, expected) in [
        (2000, date(2000, 4, 23)),
        (2019, date(2019, 4, 21)),
        (2024, date(2024, 3, 31)),
        (2025, date(2025, 4, 20)),
        (2026, date(2026, 4, 5)),
        (2038, date(2038, 4, 25)),
    ] {
        assert_eq!(easter(year), expected, "{year}");
    }
}

#[test]
fn lists_the_national_holidays_of_2026() {
    let listed: Vec<(String, String)> = BrazilHolidays::default()
        .for_year(2026)
        .into_iter()
        .map(|(day, name)| (day.to_string(), name))
        .collect();

    let expected = [
        ("2026-01-01", "Confraternização Universal"),
        ("2026-04-03", "Paixão de Cristo"),
        ("2026-04-21", "Tiradentes"),
        ("2026-05-01", "Dia do Trabalho"),
        ("2026-09-07", "Independência do Brasil"),
        ("2026-10-12", "Nossa Senhora Aparecida"),
        ("2026-11-02", "Finados"),
        ("2026-11-15", "Proclamação da República"),
        ("2026-11-20", "Dia Nacional de Zumbi e da Consciência Negra"),
        ("2026-12-25", "Natal"),
    ]
    .map(|(day, name)| (day.to_owned(), name.to_owned()));

    assert_eq!(listed, expected);
}

#[test]
fn only_includes_consciencia_negra_from_2024_on() {
    let holidays = BrazilHolidays::default();
    assert!(!holidays.is_holiday(date(2023, 11, 20)));
    assert!(holidays.is_holiday(date(2024, 11, 20)));
}

#[test]
fn includes_optional_days_and_extra_holidays_when_asked() {
    let holidays = BrazilHolidays::new(BrazilHolidaysConfig {
        include_optional: true,
        extra: vec![
            (9, 20, "Revolução Farroupilha".into()),
            (2, 29, "Leap only".into()),
        ],
    })
    .for_year(2026);

    assert_eq!(holidays[&date(2026, 2, 16)], "Carnaval");
    assert_eq!(holidays[&date(2026, 2, 17)], "Carnaval");
    assert_eq!(holidays[&date(2026, 6, 4)], "Corpus Christi");
    assert_eq!(holidays[&date(2026, 9, 20)], "Revolução Farroupilha");
    assert_eq!(holidays.len(), 14, "02-29 skipped on a non-leap year");
}

#[test]
fn checks_business_days() {
    let holidays = BrazilHolidays::default();
    assert!(holidays.is_business_day(date(2026, 10, 13))); // Tuesday
    assert!(!holidays.is_business_day(date(2026, 10, 12))); // Aparecida (Monday)
    assert!(!holidays.is_business_day(date(2026, 10, 10))); // Saturday
}

#[test]
fn adds_and_subtracts_business_days_skipping_weekends_and_holidays() {
    let holidays = BrazilHolidays::default();
    assert_eq!(
        holidays.add_business_days(date(2026, 10, 9), 1),
        date(2026, 10, 13)
    );
    assert_eq!(
        holidays.add_business_days(date(2026, 10, 13), -1),
        date(2026, 10, 9)
    );
    assert_eq!(
        holidays.add_business_days(date(2026, 12, 31), 1),
        date(2027, 1, 4)
    );
    assert_eq!(
        holidays.add_business_days(date(2026, 10, 9), 0),
        date(2026, 10, 9)
    );
}

#[tokio::test]
async fn provider_registers_the_service_from_config() {
    let env = Env::from_iter::<Vec<(String, String)>>(vec![(
        "BRAZIL_HOLIDAYS_INCLUDE_OPTIONAL".into(),
        "true".into(),
    )]);

    let app = Application::configure()
        .replace_env(env)
        .with_providers(|providers| {
            providers.add(BrazilHolidaysServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<BrazilHolidaysConfig>().extra.push((
                1,
                25,
                "Aniversário de São Paulo".into(),
            ));
        })
        .create();

    let holidays = app.resolve::<BrazilHolidays>().await;
    assert!(holidays.is_holiday(date(2026, 1, 25)));
    assert!(
        holidays.is_holiday(date(2026, 2, 17)),
        "optional days from env"
    );
}
