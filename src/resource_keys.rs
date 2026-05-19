#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceKey {
    GameBg,
    GameFg,
    Player,
    Bullet,
    CockroachMove,

    GameBgCollision,
}
