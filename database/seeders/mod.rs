use std::collections::HashMap;

use laravel::db::{self, seeder, values};
use laravel::model::create;

use crate::models::User;

struct TitleFixture {
    imdb_id: &'static str,
    title_type: &'static str,
    primary_title: &'static str,
    start_year: i32,
    end_year: Option<i32>,
    runtime_minutes: i32,
    average_rating: f64,
    num_votes: i64,
    popularity: i32,
    plot_outline: &'static str,
}

struct NameFixture {
    imdb_id: &'static str,
    primary_name: &'static str,
    birth_year: i32,
    professions: &'static str,
}

const TITLES: &[TitleFixture] = &[
    TitleFixture {
        imdb_id: "tt0111161",
        title_type: "movie",
        primary_title: "The Shawshank Redemption",
        start_year: 1994,
        end_year: None,
        runtime_minutes: 142,
        average_rating: 9.3,
        num_votes: 3_100_000,
        popularity: 28,
        plot_outline: "Two imprisoned men bond over a number of years, finding solace and eventual redemption through acts of common decency.",
    },
    TitleFixture {
        imdb_id: "tt0068646",
        title_type: "movie",
        primary_title: "The Godfather",
        start_year: 1972,
        end_year: None,
        runtime_minutes: 175,
        average_rating: 9.2,
        num_votes: 2_200_000,
        popularity: 41,
        plot_outline: "The aging patriarch of an organized crime dynasty transfers control of his clandestine empire to his reluctant son.",
    },
    TitleFixture {
        imdb_id: "tt0468569",
        title_type: "movie",
        primary_title: "The Dark Knight",
        start_year: 2008,
        end_year: None,
        runtime_minutes: 152,
        average_rating: 9.0,
        num_votes: 3_000_000,
        popularity: 22,
        plot_outline: "When the menace known as the Joker wreaks havoc and chaos on the people of Gotham, Batman must accept one of the greatest psychological and physical tests.",
    },
    TitleFixture {
        imdb_id: "tt1375666",
        title_type: "movie",
        primary_title: "Inception",
        start_year: 2010,
        end_year: None,
        runtime_minutes: 148,
        average_rating: 8.8,
        num_votes: 2_600_000,
        popularity: 12,
        plot_outline: "A thief who steals corporate secrets through dream-sharing technology is given the inverse task of planting an idea.",
    },
    TitleFixture {
        imdb_id: "tt0133093",
        title_type: "movie",
        primary_title: "The Matrix",
        start_year: 1999,
        end_year: None,
        runtime_minutes: 136,
        average_rating: 8.7,
        num_votes: 2_100_000,
        popularity: 35,
        plot_outline: "A computer hacker learns from mysterious rebels about the true nature of his reality and his role in the war against its controllers.",
    },
    TitleFixture {
        imdb_id: "tt0108052",
        title_type: "movie",
        primary_title: "Schindler's List",
        start_year: 1993,
        end_year: None,
        runtime_minutes: 195,
        average_rating: 9.0,
        num_votes: 1_400_000,
        popularity: 90,
        plot_outline: "In German-occupied Poland during World War II, industrialist Oskar Schindler gradually becomes concerned for his Jewish workforce.",
    },
    TitleFixture {
        imdb_id: "tt0816692",
        title_type: "movie",
        primary_title: "Interstellar",
        start_year: 2014,
        end_year: None,
        runtime_minutes: 169,
        average_rating: 8.7,
        num_votes: 2_300_000,
        popularity: 8,
        plot_outline: "A team of explorers travel through a wormhole in space in an attempt to ensure humanity's survival.",
    },
    TitleFixture {
        imdb_id: "tt0903747",
        title_type: "tvSeries",
        primary_title: "Breaking Bad",
        start_year: 2008,
        end_year: Some(2013),
        runtime_minutes: 49,
        average_rating: 9.5,
        num_votes: 2_400_000,
        popularity: 15,
        plot_outline: "A chemistry teacher diagnosed with inoperable lung cancer turns to manufacturing and selling methamphetamine.",
    },
    TitleFixture {
        imdb_id: "tt0944947",
        title_type: "tvSeries",
        primary_title: "Game of Thrones",
        start_year: 2011,
        end_year: Some(2019),
        runtime_minutes: 57,
        average_rating: 9.2,
        num_votes: 2_500_000,
        popularity: 31,
        plot_outline: "Nine noble families fight for control over the lands of Westeros, while an ancient enemy returns after being dormant for a millennium.",
    },
    TitleFixture {
        imdb_id: "tt2861424",
        title_type: "tvSeries",
        primary_title: "Rick and Morty",
        start_year: 2013,
        end_year: None,
        runtime_minutes: 22,
        average_rating: 9.1,
        num_votes: 650_000,
        popularity: 18,
        plot_outline: "An animated series that follows the exploits of a super scientist and his not-so-bright grandson.",
    },
    TitleFixture {
        imdb_id: "tt15239678",
        title_type: "movie",
        primary_title: "Dune: Part Two",
        start_year: 2024,
        end_year: None,
        runtime_minutes: 166,
        average_rating: 8.5,
        num_votes: 650_000,
        popularity: 5,
        plot_outline: "Paul Atreides unites with Chani and the Fremen while seeking revenge against the conspirators who destroyed his family.",
    },
    TitleFixture {
        imdb_id: "tt15398776",
        title_type: "movie",
        primary_title: "Oppenheimer",
        start_year: 2023,
        end_year: None,
        runtime_minutes: 180,
        average_rating: 8.6,
        num_votes: 1_000_000,
        popularity: 7,
        plot_outline: "The story of American scientist J. Robert Oppenheimer and his role in the development of the atomic bomb.",
    },
];

const NAMES: &[NameFixture] = &[
    NameFixture {
        imdb_id: "nm0000209",
        primary_name: "Tim Robbins",
        birth_year: 1958,
        professions: "actor,writer,director",
    },
    NameFixture {
        imdb_id: "nm0000102",
        primary_name: "Kevin Bacon",
        birth_year: 1958,
        professions: "actor,soundtrack,producer",
    },
    NameFixture {
        imdb_id: "nm0000818",
        primary_name: "Morgan Freeman",
        birth_year: 1937,
        professions: "actor,producer,soundtrack",
    },
    NameFixture {
        imdb_id: "nm0001509",
        primary_name: "Francis Ford Coppola",
        birth_year: 1939,
        professions: "director,writer,producer",
    },
    NameFixture {
        imdb_id: "nm0000108",
        primary_name: "Marlon Brando",
        birth_year: 1924,
        professions: "actor,soundtrack",
    },
    NameFixture {
        imdb_id: "nm0000401",
        primary_name: "Al Pacino",
        birth_year: 1940,
        professions: "actor,soundtrack",
    },
    NameFixture {
        imdb_id: "nm0000288",
        primary_name: "Christian Bale",
        birth_year: 1974,
        professions: "actor,soundtrack,producer",
    },
    NameFixture {
        imdb_id: "nm0005132",
        primary_name: "Heath Ledger",
        birth_year: 1979,
        professions: "actor,soundtrack",
    },
    NameFixture {
        imdb_id: "nm0000636",
        primary_name: "Christopher Nolan",
        birth_year: 1970,
        professions: "director,writer,producer",
    },
    NameFixture {
        imdb_id: "nm0000199",
        primary_name: "Leonardo DiCaprio",
        birth_year: 1974,
        professions: "actor,producer,soundtrack",
    },
    NameFixture {
        imdb_id: "nm0000709",
        primary_name: "Bryan Cranston",
        birth_year: 1956,
        professions: "actor,director,producer",
    },
    NameFixture {
        imdb_id: "nm0007138",
        primary_name: "Timothée Chalamet",
        birth_year: 1995,
        professions: "actor,soundtrack",
    },
];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let mut title_ids = HashMap::new();
    for title in TITLES {
        let id: i64 = db::table("titles")
            .insert_get_id(
                values! {
                    imdb_id: title.imdb_id,
                    title_type: title.title_type,
                    primary_title: title.primary_title,
                    original_title: title.primary_title,
                    start_year: title.start_year,
                    end_year: title.end_year,
                    runtime_minutes: title.runtime_minutes,
                    plot_outline: title.plot_outline,
                    popularity: title.popularity,
                    average_rating: title.average_rating,
                    num_votes: title.num_votes,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                },
                "id",
            )
            .await?;
        title_ids.insert(title.imdb_id, id);
    }

    let mut name_ids = HashMap::new();
    for name in NAMES {
        let id: i64 = db::table("names")
            .insert_get_id(
                values! {
                    imdb_id: name.imdb_id,
                    primary_name: name.primary_name,
                    birth_year: name.birth_year,
                    primary_professions: serde_json::json!(name.professions.split(',').collect::<Vec<_>>()),
                    popularity: 100,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                },
                "id",
            )
            .await?;
        name_ids.insert(name.imdb_id, id);
    }

    let credits: &[(&str, &str, &str, &str, i32)] = &[
        ("tt0111161", "nm0000209", "actor", "Andy Dufresne", 1),
        ("tt0111161", "nm0000818", "actor", "Ellis Boyd 'Red' Redding", 2),
        ("tt0111161", "nm0000102", "actor", "Warden Norton", 3),
        ("tt0068646", "nm0001509", "director", "", 1),
        ("tt0068646", "nm0000108", "actor", "Don Vito Corleone", 1),
        ("tt0068646", "nm0000401", "actor", "Michael Corleone", 2),
        ("tt0468569", "nm0000288", "actor", "Bruce Wayne", 1),
        ("tt0468569", "nm0005132", "actor", "The Joker", 2),
        ("tt1375666", "nm0000636", "director", "", 1),
        ("tt1375666", "nm0000199", "actor", "Dom Cobb", 1),
        ("tt0133093", "nm0000199", "actor", "Thomas A. Anderson", 1),
        ("tt0816692", "nm0000636", "director", "", 1),
        ("tt0903747", "nm0000709", "actor", "Walter White", 1),
        ("tt15239678", "nm0007138", "actor", "Paul Atreides", 1),
        ("tt15398776", "nm0000199", "actor", "J. Robert Oppenheimer", 1),
    ];

    let rows: Vec<_> = credits
        .iter()
        .map(|(title, name, category, characters, ordering)| {
            values! {
                title_id: title_ids[title],
                name_id: name_ids[name],
                category: *category,
                characters: if characters.is_empty() { None } else { Some(*characters) },
                ordering: *ordering,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            }
        })
        .collect();
    db::table("credits").insert(rows).await?;

    Ok(())
}
