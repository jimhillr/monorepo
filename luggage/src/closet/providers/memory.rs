use std::{
    collections::HashMap,
    sync::{Arc, PoisonError, RwLock},
};

use serde::{Deserialize, Serialize};

use crate::{
    closet::closet::{ClosetCreator, ClosetDeleter, ClosetReader, ClosetUpdater},
    core::core::LuggageId,
    cube::cube::{Cube, CubeHeader},
    error::LuggageError,
};

/// Where a cube is kept: its definition, then its id.
type CubeKey = (LuggageId, LuggageId);

fn key_of(header: &CubeHeader) -> CubeKey {
    (header.definition, header.id)
}

/// A closet that keeps its cubes in this process's memory and loses them when
/// it stops. Clones share the same cubes.
#[derive(Clone, Default)]
pub struct MemoryClosetProvider {
    cubes: Arc<RwLock<HashMap<CubeKey, serde_json::Value>>>,
}

impl<T> From<PoisonError<T>> for LuggageError {
    fn from(_value: PoisonError<T>) -> Self {
        LuggageError::Unknown
    }
}

impl ClosetCreator for MemoryClosetProvider {
    /// Fails when the closet already holds this cube.
    async fn create<T>(&self, cube: Cube<T>) -> Result<CubeHeader, LuggageError>
    where
        T: Serialize + Send + 'static,
    {
        let content = serde_json::to_value(cube.content)?;
        let mut cubes = self.cubes.write()?;
        let key = key_of(&cube.header);
        if cubes.contains_key(&key) {
            return Err(LuggageError::Unknown);
        }
        cubes.insert(key, content);
        Ok(cube.header)
    }
}

impl ClosetReader for MemoryClosetProvider {
    /// A cube the closet doesn't hold reads as one with no content.
    async fn read<T>(&self, header: CubeHeader) -> Result<Cube<T>, LuggageError>
    where
        T: for<'a> Deserialize<'a> + Send,
    {
        let saved = self.cubes.read()?.get(&key_of(&header)).cloned();
        let content = serde_json::from_value(saved.unwrap_or_default())?;
        Ok(Cube { header, content })
    }
}

impl ClosetUpdater for MemoryClosetProvider {
    /// Fails when the closet doesn't hold this cube.
    async fn update<T>(&self, cube: Cube<T>) -> Result<CubeHeader, LuggageError>
    where
        T: Serialize + Send + 'static,
    {
        let content = serde_json::to_value(cube.content)?;
        match self.cubes.write()?.get_mut(&key_of(&cube.header)) {
            Some(saved) => *saved = content,
            None => return Err(LuggageError::Unknown),
        }
        Ok(cube.header)
    }
}

impl ClosetDeleter for MemoryClosetProvider {
    async fn delete(&self, header: CubeHeader) -> Result<(), LuggageError> {
        self.cubes.write()?.remove(&key_of(&header));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::error::Result;
    use uuid::Uuid;

    use super::*;

    #[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
    struct TestContent {
        name: String,
    }

    fn cube_named(name: &str) -> Cube<TestContent> {
        Cube::new(
            CubeHeader::new(Uuid::now_v7()),
            TestContent { name: name.into() },
        )
    }

    #[tokio::test]
    async fn create_then_read_test_content() -> Result<()> {
        let closet = MemoryClosetProvider::default();
        let cube = cube_named("test");
        let header = closet.create(cube.clone()).await?;
        let saved: Cube<TestContent> = closet.read(header).await?;
        assert_eq!(cube.content, saved.content);
        Ok(())
    }

    #[tokio::test]
    async fn create_twice_fails_and_keeps_the_first() -> Result<()> {
        let closet = MemoryClosetProvider::default();
        let cube = cube_named("first");
        let header = closet.create(cube.clone()).await?;
        let second = Cube::new(
            header.clone(),
            TestContent {
                name: "second".into(),
            },
        );
        assert!(closet.create(second).await.is_err());
        let saved: Cube<TestContent> = closet.read(header).await?;
        assert_eq!(cube.content, saved.content);
        Ok(())
    }

    #[tokio::test]
    async fn create_then_update_test_content() -> Result<()> {
        let closet = MemoryClosetProvider::default();
        let header = closet.create(cube_named("original")).await?;
        let updated = Cube::new(
            header.clone(),
            TestContent {
                name: "updated".into(),
            },
        );
        let updated_header = closet.update(updated.clone()).await?;
        assert_eq!(header.id, updated_header.id);
        let saved: Cube<TestContent> = closet.read(updated_header).await?;
        assert_eq!(updated.content, saved.content);
        Ok(())
    }

    #[tokio::test]
    async fn update_of_a_missing_cube_fails() {
        let closet = MemoryClosetProvider::default();
        assert!(closet.update(cube_named("missing")).await.is_err());
    }

    #[tokio::test]
    async fn create_then_delete_test_content() -> Result<()> {
        let closet = MemoryClosetProvider::default();
        let header = closet.create(cube_named("to_be_deleted")).await?;
        closet.delete(header.clone()).await?;
        let saved: Cube<TestContent> = closet.read(header).await?;
        assert_eq!(None, saved.content);
        Ok(())
    }

    #[tokio::test]
    async fn clones_share_cubes() -> Result<()> {
        let closet = MemoryClosetProvider::default();
        let cube = cube_named("shared");
        let header = closet.clone().create(cube.clone()).await?;
        let saved: Cube<TestContent> = closet.read(header).await?;
        assert_eq!(cube.content, saved.content);
        Ok(())
    }
}
