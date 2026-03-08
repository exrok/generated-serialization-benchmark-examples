pub fn to_json<T: musli::en::Encode<musli::mode::Text>>(value: &T) -> String {
    musli::json::to_string(value).unwrap()
}
pub fn from_json<T: for<'a> musli::de::Decode<'a, musli::mode::Text, musli::alloc::Global>>(
    s: &str,
) -> T {
    musli::json::from_str::<T>(s).unwrap()
}
pub fn to_binary<T: musli::en::Encode<musli::mode::Binary>>(value: &T) -> Vec<u8> {
    musli::storage::to_vec(value).unwrap()
}
pub fn from_binary<T: for<'a> musli::de::Decode<'a, musli::mode::Binary, musli::alloc::Global>>(
    bytes: &[u8],
) -> T {
    musli::storage::from_slice(bytes).unwrap()
}
