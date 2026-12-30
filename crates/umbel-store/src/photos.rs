//! Photos, kept inside the encrypted library with their metadata already removed by the
//! app (spec FR-004, FR-026; data-model.md "photo").

use rusqlite::{OptionalExtension, params};
use umbel_core::Id;
use umbel_core::model::Photo;

use crate::error::{Error, Result};
use crate::library::{Library, Now};

/// A processed photo from the app: re-encoded, no metadata, at most 2,048 and 256 px.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewPhoto {
    pub image: Vec<u8>,
    pub thumb: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// When it was taken, from the image's capture time (then discarded), else now.
    pub taken_at: i64,
    pub tz: String,
    pub caption: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhotoRow {
    pub id: Id,
    pub plant_id: Id,
    pub taken_at: i64,
    pub tz: String,
    pub width: u32,
    pub height: u32,
    pub caption: Option<String>,
}

fn caption(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
}

impl Library {
    /// Adds a photo to a plant; the first one becomes its cover.
    pub fn add_photo(&mut self, plant: Id, photo: NewPhoto, now: &Now) -> Result<Id> {
        let max = Photo::IMAGE_MAX_PX;
        if photo.width == 0 || photo.height == 0 || photo.width > max || photo.height > max {
            return Err(Error::Invalid("Photo.image"));
        }
        if photo.image.is_empty() || photo.thumb.is_empty() {
            return Err(Error::Invalid("Photo.thumb"));
        }
        if !umbel_core::time::is_zone(&photo.tz) {
            return Err(Error::Invalid("Photo.tz"));
        }
        let id = self.new_id(now)?;
        let hlc = self.tick(now).raw() as i64;
        let me = self.me();
        self.write(|tx| {
            tx.execute(
                "INSERT INTO photo (id, plant_id, taken_at, tz, image, thumb, width, height, caption, created_by, hlc)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    id.as_bytes(),
                    plant.as_bytes(),
                    photo.taken_at,
                    photo.tz,
                    photo.image,
                    photo.thumb,
                    photo.width,
                    photo.height,
                    caption(photo.caption.as_deref()),
                    me.as_bytes(),
                    hlc
                ],
            )
            .map_err(|e| match e.sqlite_error_code() {
                Some(rusqlite::ErrorCode::ConstraintViolation) => Error::NotFound,
                _ => e.into(),
            })?;
            tx.execute(
                "UPDATE plant SET cover_photo_id = ?2 WHERE id = ?1 AND cover_photo_id IS NULL",
                params![plant.as_bytes(), id.as_bytes()],
            )?;
            Ok(id)
        })
    }

    /// A plant's photos, newest first.
    pub fn photos(&self, plant: Id) -> Result<Vec<PhotoRow>> {
        let mut statement = self.conn().prepare_cached(
            "SELECT id, plant_id, taken_at, tz, width, height, caption FROM photo
             WHERE plant_id = ?1 ORDER BY taken_at DESC, id DESC",
        )?;
        let rows = statement.query_map([plant.as_bytes()], |row| {
            let id: Vec<u8> = row.get(0)?;
            let plant: Vec<u8> = row.get(1)?;
            Ok((
                id,
                plant,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        })?;
        rows.map(|r| {
            let (id, plant, taken_at, tz, width, height, caption) = r?;
            Ok(PhotoRow {
                id: Id::from_slice(&id).ok_or(Error::Damaged)?,
                plant_id: Id::from_slice(&plant).ok_or(Error::Damaged)?,
                taken_at,
                tz,
                width,
                height,
                caption,
            })
        })
        .collect()
    }

    /// A photo's bytes: the thumbnail, or the full image.
    pub fn photo_bytes(&self, id: Id, thumbnail: bool) -> Result<Vec<u8>> {
        let sql = if thumbnail {
            "SELECT thumb FROM photo WHERE id = ?1"
        } else {
            "SELECT image FROM photo WHERE id = ?1"
        };
        self.conn()
            .query_row(sql, [id.as_bytes()], |row| row.get(0))
            .optional()?
            .ok_or(Error::NotFound)
    }

    pub fn caption_photo(&mut self, id: Id, text: Option<&str>, now: &Now) -> Result<()> {
        let hlc = self.tick(now).raw() as i64;
        let text = caption(text);
        self.write(|tx| {
            if tx.execute(
                "UPDATE photo SET caption = ?2, hlc = ?3 WHERE id = ?1",
                params![id.as_bytes(), text, hlc],
            )? == 0
            {
                return Err(Error::NotFound);
            }
            Ok(())
        })
    }

    /// Deletes a photo; if it was the cover, the newest remaining photo becomes the cover.
    pub fn delete_photo(&mut self, id: Id) -> Result<()> {
        self.write(|tx| {
            let plant: Option<Vec<u8>> = tx
                .query_row(
                    "SELECT plant_id FROM photo WHERE id = ?1",
                    [id.as_bytes()],
                    |r| r.get(0),
                )
                .optional()?;
            let plant = plant.ok_or(Error::NotFound)?;
            tx.execute("DELETE FROM photo WHERE id = ?1", [id.as_bytes()])?;
            tx.execute(
                "UPDATE plant SET cover_photo_id = (SELECT id FROM photo WHERE plant_id = ?1
                     ORDER BY taken_at DESC, id DESC LIMIT 1)
                 WHERE id = ?1 AND cover_photo_id IS NULL",
                [plant],
            )?;
            Ok(())
        })
    }
}
