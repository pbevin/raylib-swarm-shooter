# Swarm Shooter

This is a Rust port of Blue Fever Software's [Swarm Shooter](https://www.youtube.com/playlist?list=PLZ1QII7yudbd8bgyvoNkYYqtpSSG5UYtS). The original code is [on their GitHub](https://github.com/bluefeversoft/raylib-swarm-shooter).

## Rust Notes

### Raylib's application directory

The application directory is the one containing the game executable. In the original C++ code, this is the `build` subdirectory, but when running with `cargo run`, it is `target/debug`. This means that we need to go up two levels instead of one to find the assets directory.

So this C++ code:
```cxx
TextFormat("%s/../assets/images", GetApplicationDirectory())
```

becomes this Rust code:
```rust
format!("{}/../assets/images", rl.application_directory())
```

### Object Management Strategy

There are a few places in the C++ code where objects hold pointers to other (mutable) objects:
* Circle Colliders point to the transforms of their owning objects so they can check for collisions
* Enemies point to the player so they can advance on the position

The risk here is that an object could be moved in memory or destroyed while the
pointer is still available. For example, if `BulletManager.hpp` had declared
`std::vector<Bullet> _pool` instead of `std::vector<std::unique_ptr<Bullet>>
_pool`, then spawning a new bullet could reallocate the vector's
storage and invalidate all the circle colliders.

I've used a different strategy for the Rust code: don't store pointers or
references long-term, but instead pass references (or even whole objects) down
to where they are needed. So Bullet and Enemy each have a `collider()` method
that returns an ephemeral Collider object that snapshots the transform at the
time it was created.

For pointers to immutable objects, we use `Arc` (similar to `std::shared_ptr`); see
"Shared Objects" below.

### Global variables

The C++ code uses a few global variables, such as `game_config::debug`. Rust doesn't have a great story for this in general, but luckily everything we need can be turned into an atomic type and made static:

```rust
// src/game_config.rs
use std::sync::atomic::{AtomicBool, Ordering};

static DEBUG_MODE: AtomicBool = AtomicBool::new(false);

pub fn toggle_debug_mode() {
    DEBUG_MODE.fetch_xor(true, Ordering::Relaxed);
}

pub fn is_debug_mode() {
    DEBUG_MODE.load(Ordering::Relaxed)
}
```

### Singleton objects

This is a more heavyweight version of global variables, and it's more involved in Rust because the language really wants you to prioritize data safety. There are three main options; I've chosen the last.

1. **OnceLock** - this is closest to a literal translation of the C++. We need the `Mutex` because state is being modified.
    ```rust
    use std::sync::OnceLock;

    static INSTANCE: OnceLock<Mutex<GameInput>> = OnceLock::new();

    fn game_input() -> &'static Mutex<GameInput> {
        INSTANCE.get_or_init(|| Mutex::new(GameInput::default()))
    }
    ```
2. **LazyLock** - this is similar, but puts the initialization with the instance declaration, rather than the accessors:
    ```rust
    use std::sync::LazyLock;

    static GAME_INPUT: LazyLock<Mutex<GameInput>> =
        LazyLock::new(|| Mutex::new(GameInput::default()));
    ```
3. Don't make the object global; just thread it through paramters. Given that we're already doing this for raylib handles, it makes more sense here.

### Shared objects

The collision map can potentially be shared between objects, and Rust needs to keep track of this so it can deallocate it when there are no more references. We do this with an Arc ("atomic reference counted pointer"):
- `main` wraps the collision map in an Arc when it's created;
- `Player` holds a clone of the Arc (the clone is cheap because it's just the pointer, not the whole object)

### Option types

In C++, every pointer is optional - it could point to a real object or be null. In Rust, things that could be null have to be declared as `Optional<T>`. For example, in Player, the collision map is Option<Arc<CollisionMap>>.

### Draw Handles and the Type System

When you open a window in `raylib-rs`, you get back two objects: `rl`, the Raylib window handle, and `thread`, a reference to Raylib's thread. These are globals in C++, but in Rust, we need to pass them around.

To draw anything, you also need a draw handle, and all the draw functions are methods on this object. So whereas in C++ you'd write:
```cpp
BeginDrawing();
    ClearBackground(RAYWHITE);
    DrawText("Hello, world!", 190, 200, 20, LIGHTGRAY);
EndDrawing();
```

in Rust, you would do this:
```rust
let mut d: RaylibDrawHandle = rl.begin_drawing(&thread); // you would leave out the type normally
d.clear_background(Color::RAYWHITE);
d.draw_text("Hello, world!", 1920, 200, 20, Color::LIGHTGRAY);
```

To draw to a render texture (which we do here to support window resizing), you get a different kind of handle:
```rust
let mut d: RaylibTextureMode<RaylibHandle> = rl.begin_texture_mode(&thread, &mut render_texture);
d.clear_background(Color::RAYWHITE);
d.draw_text("Hello, world!", 1920, 200, 20, Color::LIGHTGRAY);
```

To draw with a camera, you'd get yet another kind of handle (again, you wouldn't write the types explicitly, I'm just setting up for later):
```rust
let mut d: RaylibTextureMode<RaylibHandle> = rl.begin_texture_mode(&thread, &mut render_texture);
let mut d_camera: RaylibMode2D<RaylibTextureMode<RaylibHandle>> = d.begin_mode2D(camera);
d_camera.draw_text("Hello, world!", 1920, 200, 20, Color::LIGHTGRAY);
```

Now, we're going to need to pass these around:

```rust
let mut d = rl.begin_texture_mode(&thread, &mut render_texture);
let mut d_camera = d.begin_mode2D(camera);
player.draw(&mut d_camera);
```

When we define `Player::draw()`, we'll need to give its draw handle a type:
```rust
impl Player {
    fn draw(&self, d: &mut RaylibDrawHandle) { ... } // not how we do it!
}
```

But that's not very good - we can only call it with a top-level draw handle! If we passed in `d_camera`, the type checker would tell us we're trying to pass off a `RaylibMode2D<RaylibTextureMode<RaylibHandle>>` as a `RaylibDrawHandle`. Now, we *could* solve it like this:
```rust
impl Player {
    fn draw(&self, d: &mut RaylibMode2D<RaylibTextureMode<RaylibHandle>>) { ... } // also not how we do it, thankfully!
}
```

But now, as they say, we have two problems: the type name is awful, and we still don't have any flexibility on the kind of draw handle.

Fortunately, Rust has a solution for this: `impl` types, which say "I don't care what actual type this is, as long as it implements a particular interface (trait):
```rust
impl Player {
    fn draw(&self, d: &mut impl RaylibDraw) { ... } // This is how we do it
}
```
