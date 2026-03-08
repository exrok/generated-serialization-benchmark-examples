use serde_derive::{Deserialize, Serialize};
#[derive(Clone, Deserialize, Serialize)]
pub enum PostMedium {
    Text {
        body: String,
    },
    Image {
        url: String,
        width: u32,
        height: u32,
    },
    Video {
        url: String,
        thumbnail_url: String,
        duration_secs: u32,
    },
}

#[derive(Clone, Deserialize, Serialize)]
pub enum NotificationKind {
    Like,
    Comment,
    Follow,
    Mention,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Timestamp {
    pub ms: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Deserialize, Serialize)]
pub struct UserId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Deserialize, Serialize)]
pub struct PostId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Deserialize, Serialize)]
pub struct CommentId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Deserialize, Serialize)]
pub struct GroupChatId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Deserialize, Serialize)]
pub struct MessageId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Deserialize, Serialize)]
pub struct NotificationId(pub u64);
#[derive(Clone, Deserialize, Serialize)]
pub struct User {
    pub id: UserId,
    #[serde(rename = "userName")]
    pub username: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub bio: Option<String>,
    #[serde(rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: Timestamp,
    #[serde(rename = "followerCount")]
    pub follower_count: u32,
    #[serde(rename = "followingCount")]
    pub following_count: u32,
    pub verified: bool,
    pub email: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct UserSummary {
    pub id: UserId,
    #[serde(rename = "userName")]
    pub username: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    pub verified: bool,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct FollowRelation {
    #[serde(rename = "followerId")]
    pub follower_id: UserId,
    #[serde(rename = "followingId")]
    pub following_id: UserId,
    #[serde(rename = "createdAt")]
    pub created_at: Timestamp,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct ChatMessage {
    pub id: MessageId,
    #[serde(rename = "senderId")]
    pub sender_id: UserId,
    #[serde(rename = "groupId")]
    pub group_id: GroupChatId,
    pub content: String,
    pub timestamp: Timestamp,
    pub edited: bool,
    #[serde(rename = "replyTo")]
    pub reply_to: Option<MessageId>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct GroupChat {
    pub id: GroupChatId,
    pub name: String,
    pub description: Option<String>,
    pub members: Vec<UserId>,
    #[serde(rename = "createdAt")]
    pub created_at: Timestamp,
    #[serde(rename = "adminId")]
    pub admin_id: UserId,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Post {
    pub id: PostId,
    #[serde(rename = "authorId")]
    pub author_id: UserId,
    pub medium: PostMedium,
    pub caption: String,
    #[serde(rename = "likeCount")]
    pub like_count: u32,
    #[serde(rename = "createdAt")]
    pub created_at: Timestamp,
    pub tags: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct PostComment {
    pub id: CommentId,
    #[serde(rename = "postId")]
    pub post_id: PostId,
    #[serde(rename = "authorId")]
    pub author_id: UserId,
    pub text: String,
    pub timestamp: Timestamp,
    pub likes: u32,
    #[serde(rename = "replyTo")]
    pub reply_to: Option<CommentId>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Notification {
    pub id: NotificationId,
    #[serde(rename = "userId")]
    pub user_id: UserId,
    pub kind: NotificationKind,
    #[serde(rename = "sourceId")]
    pub source_id: UserId,
    #[serde(rename = "referenceId")]
    pub reference_id: PostId,
    pub message: String,
    pub read: bool,
    pub timestamp: Timestamp,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Database {
    pub users: Vec<User>,
    pub posts: Vec<Post>,
    #[serde(rename = "postComments")]
    pub comments: Vec<PostComment>,
    #[serde(rename = "groupChats")]
    pub group_chats: Vec<GroupChat>,
    pub messages: Vec<ChatMessage>,
    pub notifications: Vec<Notification>,
    pub followers: Vec<FollowRelation>,
}

#[derive(Clone, Deserialize)]
pub struct CreatePostRequest {
    #[serde(rename = "authorId")]
    pub author_id: UserId,
    pub medium: PostMedium,
    pub caption: String,
    pub tags: Vec<String>,
}

#[derive(Clone, Deserialize)]
pub struct SendMessageRequest {
    #[serde(rename = "senderId")]
    pub sender_id: UserId,
    #[serde(rename = "groupId")]
    pub group_id: GroupChatId,
    pub content: String,
    #[serde(rename = "replyTo")]
    pub reply_to: Option<MessageId>,
}

#[derive(Clone, Deserialize)]
pub struct AddCommentRequest {
    #[serde(rename = "postId")]
    pub post_id: PostId,
    #[serde(rename = "authorId")]
    pub author_id: UserId,
    pub text: String,
    #[serde(rename = "replyTo")]
    pub reply_to: Option<CommentId>,
}

#[derive(Clone, Deserialize)]
pub struct GetFeedRequest {
    #[serde(rename = "userId")]
    pub user_id: UserId,
    pub limit: u32,
}

#[derive(Clone, Serialize)]
pub struct FeedResponse {
    pub posts: Vec<Post>,
}

#[derive(Clone, Serialize)]
pub struct ProfileResponse {
    pub user: User,
    pub posts: Vec<Post>,
    pub followers: Vec<UserSummary>,
}

#[derive(Clone, Serialize)]
pub struct UserData {
    pub user: User,
    pub posts: Vec<Post>,
    pub followers: Vec<UserSummary>,
}
