//! Places and plants (tasks T030; spec FR-001 to FR-003).

use umbel_core::Id;
use umbel_store::plants::{NewPlant, PlantChanges};
use umbel_store::{Error, Library, Now};

fn now() -> Now {
    Now {
        utc_ms: 1_798_600_000_000,
        tz: "Europe/London".into(),
    }
}

fn library() -> (tempfile::TempDir, Library) {
    let dir = tempfile::tempdir().unwrap();
    let (library, _) = Library::open(&dir.path().join("library.db"), &[4; 32], &now()).unwrap();
    (dir, library)
}

fn named(name: &str) -> NewPlant {
    NewPlant {
        name: name.into(),
        ..NewPlant::default()
    }
}

fn count(library: &Library, sql: &str, plant: Id) -> i64 {
    library
        .conn()
        .query_row(sql, [plant.as_bytes()], |row| row.get(0))
        .unwrap()
}

#[test]
fn add_name_only_creates_home() {
    let (_dir, mut library) = library();
    let fern = library.add_plant(named("  Fern "), &now()).unwrap();
    let places = library.places().unwrap();
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].name, "Home");
    let row = library.plant(fern).unwrap();
    assert_eq!(row.name, "Fern");
    assert_eq!(row.place_name, "Home");
    assert_eq!(row.species_id, None);

    // Its default plans: watering learned, root check every 180 days, feeding off.
    let plans: Vec<(String, String, Option<i64>, i64, String)> = {
        let mut s = library
            .conn()
            .prepare("SELECT task, mode, pinned_days, active, started_on FROM care_plan WHERE plant_id = ?1 ORDER BY task")
            .unwrap();
        s.query_map([fern.as_bytes()], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    };
    assert_eq!(
        plans,
        [
            (
                "fertilise".into(),
                "pinned".into(),
                Some(21),
                0,
                "2026-12-30".into()
            ),
            (
                "root_check".into(),
                "pinned".into(),
                Some(180),
                1,
                "2026-12-30".into()
            ),
            (
                "water".into(),
                "learned".into(),
                None,
                1,
                "2026-12-30".into()
            ),
        ]
    );

    // The next plant without a room goes to the first room, not another "Home".
    library.add_plant(named("Pothos"), &now()).unwrap();
    assert_eq!(library.places().unwrap().len(), 1);
    assert_eq!(library.places().unwrap()[0].plants, 2);
}

#[test]
fn names_follow_the_rules() {
    let (_dir, mut library) = library();
    assert_eq!(
        library.add_plant(named("  "), &now()),
        Err(Error::Invalid("Plant.name"))
    );
    assert_eq!(
        library.add_plant(named(&"a".repeat(61)), &now()),
        Err(Error::Invalid("Plant.name"))
    );
    let kitchen = library.add_place("Kitchen", &now()).unwrap();
    assert_eq!(
        library.add_place("kitchen", &now()),
        Err(Error::Invalid("Place.name"))
    );
    let hall = library.add_place("Hall", &now()).unwrap();
    assert_eq!(
        library.rename_place(hall, "KITCHEN", &now()),
        Err(Error::Invalid("Place.name"))
    );
    library.rename_place(hall, "Hallway", &now()).unwrap();
    library.reorder_places(&[hall, kitchen], &now()).unwrap();
    let names: Vec<_> = library
        .places()
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(names, ["Hallway", "Kitchen"]);
    assert_eq!(
        library.reorder_places(&[hall], &now()),
        Err(Error::Invalid("Place.sort"))
    );
}

#[test]
fn archive_restore() {
    let (_dir, mut library) = library();
    let fern = library.add_plant(named("Fern"), &now()).unwrap();
    library.archive_plant(fern, &now()).unwrap();
    assert!(library.plants(false).unwrap().is_empty());
    assert_eq!(library.plants(true).unwrap().len(), 1);
    assert!(library.plant(fern).unwrap().archived);
    assert_eq!(library.archive_plant(fern, &now()), Err(Error::NotFound));
    library.restore_plant(fern, &now()).unwrap();
    assert_eq!(library.plants(false).unwrap().len(), 1);
    assert_eq!(
        count(
            &library,
            "SELECT count(*) FROM care_plan WHERE plant_id = ?1",
            fern
        ),
        3
    );
}

#[test]
fn delete_cascades() {
    let (_dir, mut library) = library();
    let fern = library.add_plant(named("Fern"), &now()).unwrap();
    library
        .add_photo(
            fern,
            umbel_store::photos::NewPhoto {
                image: vec![1, 2, 3],
                thumb: vec![1],
                width: 10,
                height: 10,
                taken_at: 0,
                tz: "Europe/London".into(),
                caption: None,
            },
            &now(),
        )
        .unwrap();
    let kitchen = library.add_place("Kitchen", &now()).unwrap();
    library
        .update_plant(
            fern,
            PlantChanges {
                place_id: Some(kitchen),
                ..Default::default()
            },
            true,
            &now(),
        )
        .unwrap();
    assert_eq!(
        count(
            &library,
            "SELECT count(*) FROM event WHERE plant_id = ?1",
            fern
        ),
        1
    );

    library.delete_plant(fern).unwrap();
    for table in ["care_plan", "event", "photo"] {
        let sql = format!("SELECT count(*) FROM {table} WHERE plant_id = ?1");
        assert_eq!(count(&library, &sql, fern), 0, "{table}");
    }
    assert_eq!(library.plant(fern), Err(Error::NotFound));
}

#[test]
fn remove_place_not_empty() {
    let (_dir, mut library) = library();
    let kitchen = library.add_place("Kitchen", &now()).unwrap();
    let fern = library
        .add_plant(
            NewPlant {
                place_id: Some(kitchen),
                ..named("Fern")
            },
            &now(),
        )
        .unwrap();
    library.archive_plant(fern, &now()).unwrap();
    assert_eq!(
        library.remove_place(kitchen),
        Err(Error::PlaceNotEmpty),
        "archived plants count"
    );
    library.delete_plant(fern).unwrap();
    library.remove_place(kitchen).unwrap();
    assert!(library.places().unwrap().is_empty());
}

#[test]
fn move_with_light_change_records_moved() {
    let (_dir, mut library) = library();
    let kitchen = library.add_place("Kitchen", &now()).unwrap();
    let bedroom = library.add_place("Bedroom", &now()).unwrap();
    let fern = library
        .add_plant(
            NewPlant {
                place_id: Some(kitchen),
                ..named("Fern")
            },
            &now(),
        )
        .unwrap();
    library
        .update_plant(
            fern,
            PlantChanges {
                place_id: Some(bedroom),
                ..Default::default()
            },
            true,
            &now(),
        )
        .unwrap();
    assert_eq!(library.plant(fern).unwrap().place_name, "Bedroom");
    let payload: String = library
        .conn()
        .query_row(
            "SELECT payload FROM event WHERE plant_id = ?1 AND kind = 'change'",
            [fern.as_bytes()],
            |r| r.get(0),
        )
        .unwrap();
    assert!(payload.contains(r#""what":"moved""#), "{payload}");
}

#[test]
fn move_without_light_change() {
    let (_dir, mut library) = library();
    let kitchen = library.add_place("Kitchen", &now()).unwrap();
    let bedroom = library.add_place("Bedroom", &now()).unwrap();
    let fern = library
        .add_plant(
            NewPlant {
                place_id: Some(kitchen),
                ..named("Fern")
            },
            &now(),
        )
        .unwrap();
    library
        .update_plant(
            fern,
            PlantChanges {
                place_id: Some(bedroom),
                name: Some("Boston fern".into()),
                notes: Some(Some("From the market".into())),
                ..Default::default()
            },
            false,
            &now(),
        )
        .unwrap();
    let row = library.plant(fern).unwrap();
    assert_eq!(
        (row.place_name.as_str(), row.name.as_str()),
        ("Bedroom", "Boston fern")
    );
    assert_eq!(row.notes.as_deref(), Some("From the market"));
    assert_eq!(
        count(
            &library,
            "SELECT count(*) FROM event WHERE plant_id = ?1",
            fern
        ),
        0
    );
}
