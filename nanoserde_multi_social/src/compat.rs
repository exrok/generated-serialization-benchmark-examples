pub fn to_json(value: &impl nanoserde::SerJson) -> String {
    value.serialize_json()
}
pub fn from_json<T: nanoserde::DeJson>(s: &str) -> T {
    T::deserialize_json(s).unwrap()
}
pub fn to_binary(value: &impl nanoserde::SerBin) -> Vec<u8> {
    nanoserde::SerBin::serialize_bin(value)
}
pub fn from_binary<T: nanoserde::DeBin>(bytes: &[u8]) -> T {
    T::deserialize_bin(bytes).unwrap()
}
