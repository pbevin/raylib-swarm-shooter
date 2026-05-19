use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};

use anyhow::Result;
use raylib::prelude::*;

use crate::pixel_map::PixelMap;
use crate::resource_keys::ResourceKey;

static INSTANCE: LazyLock<RwLock<ResourceManager>> =
    LazyLock::new(|| RwLock::new(ResourceManager::new()));

pub fn init_resource_manager(rl: &mut RaylibHandle, thread: &RaylibThread) -> Result<()> {
    INSTANCE.write().unwrap().load(rl, thread)?;
    Ok(())
}

/// Get a texture from the resource manager. Panics if the texture is not loaded.
pub fn get_texture(key: ResourceKey) -> Arc<Texture2D> {
    let reader = INSTANCE.read().unwrap();

    let Some(texture) = reader.texture(key) else {
        panic!("Texture not loaded for resource key: {key:?}");
    };

    texture.clone()
}

pub fn get_image(key: ResourceKey) -> Arc<PixelMap> {
    let reader = INSTANCE.read().unwrap();

    let Some(image) = reader.image(key) else {
        panic!("Image not loaded for resource key: {key:?}");
    };

    image.clone()
}

#[derive(Debug, Default)]
struct ResourceManager {
    textures: HashMap<ResourceKey, Arc<Texture2D>>,
    images: HashMap<ResourceKey, Arc<PixelMap>>,
}

impl ResourceManager {
    fn new() -> Self {
        Self {
            textures: HashMap::new(),
            images: HashMap::new(),
        }
    }

    fn load(&mut self, rl: &mut RaylibHandle, thread: &RaylibThread) -> Result<()> {
        self.load_texture(ResourceKey::GameBg, "Floor.png", rl, thread)?;
        self.load_texture(ResourceKey::GameFg, "Walls.png", rl, thread)?;
        self.load_texture(
            ResourceKey::Player,
            "survivor-idle_shotgun_0.png",
            rl,
            thread,
        )?;

        self.load_image(ResourceKey::GameBgCollision, "gameBgCollision.png", rl)?;

        rl.trace_log(
            TraceLogLevel::LOG_INFO,
            &format!(
                "ResourceManager: loaded {} textures and {} images",
                self.textures.len(),
                self.images.len()
            ),
        );
        Ok(())
    }

    fn texture(&self, key: ResourceKey) -> Option<Arc<Texture2D>> {
        self.textures.get(&key).cloned()
    }

    fn image(&self, key: ResourceKey) -> Option<Arc<PixelMap>> {
        self.images.get(&key).cloned()
    }

    fn load_texture(
        &mut self,
        key: ResourceKey,
        filename: &str,
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
    ) -> Result<()> {
        let texture = rl.load_texture(&thread, &self.build_image_path(rl, filename))?;
        self.textures.insert(key, Arc::new(texture));
        Ok(())
    }

    fn load_image(
        &mut self,
        key: ResourceKey,
        filename: &str,
        rl: &mut RaylibHandle,
    ) -> Result<()> {
        let image = Image::load_image(&self.build_image_path(rl, filename))?;
        self.images.insert(key, Arc::new(image.into()));
        Ok(())
    }

    fn build_image_path(&self, rl: &RaylibHandle, filename: &str) -> String {
        let app_dir = rl.application_directory();
        format!("{app_dir}/../../assets/images/{filename}")
    }
}
