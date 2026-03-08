pub fn to_json(value: &impl jsony::ToJson) -> String {
    jsony::to_json(value)
}
pub fn from_json<T: for<'a> jsony::FromJson<'a>>(s: &str) -> T {
    jsony::from_json::<T>(s).unwrap()
}
pub fn to_binary(value: &impl jsony::ToBinary) -> Vec<u8> {
    jsony::to_binary(value)
}
pub fn from_binary<T: for<'a> jsony::FromBinary<'a>>(bytes: &[u8]) -> T {
    jsony::from_binary::<T>(bytes).unwrap()
}
