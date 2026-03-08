pub fn to_json(value: &impl serde::Serialize) -> String {
    serde_json::to_string(value).unwrap()
}
pub fn from_json<'a, T: serde::de::DeserializeOwned>(s: &str) -> T {
    serde_json::from_str::<T>(s).unwrap()
}
pub fn to_binary(value: &impl serde::Serialize) -> Vec<u8> {
    bincode::serialize(value).unwrap()
}
pub fn from_binary<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> T {
    bincode::deserialize(bytes).unwrap()
}
