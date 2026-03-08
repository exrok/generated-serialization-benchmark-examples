use nanoserde::{DeBin, DeJson, SerBin, SerJson};
#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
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

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub enum NotificationKind {
    Like,
    Comment,
    Follow,
    Mention,
}

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct Timestamp {
    pub ms: i64,
}

#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, DeBin, SerBin, DeJson, SerJson,
)]
#[nserde(transparent)]
pub struct UserId(pub u64);
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, DeBin, SerBin, DeJson, SerJson,
)]
#[nserde(transparent)]
pub struct PostId(pub u64);
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, DeBin, SerBin, DeJson, SerJson,
)]
#[nserde(transparent)]
pub struct CommentId(pub u64);
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, DeBin, SerBin, DeJson, SerJson,
)]
#[nserde(transparent)]
pub struct GroupChatId(pub u64);
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, DeBin, SerBin, DeJson, SerJson,
)]
#[nserde(transparent)]
pub struct MessageId(pub u64);
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, DeBin, SerBin, DeJson, SerJson,
)]
#[nserde(transparent)]
pub struct NotificationId(pub u64);
#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct User {
    pub id: UserId,
    #[nserde(rename = "userName")]
    pub username: String,
    #[nserde(rename = "displayName")]
    pub display_name: String,
    pub bio: Option<String>,
    #[nserde(rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    #[nserde(rename = "createdAt")]
    pub created_at: Timestamp,
    #[nserde(rename = "followerCount")]
    pub follower_count: u32,
    #[nserde(rename = "followingCount")]
    pub following_count: u32,
    pub verified: bool,
    pub email: Option<String>,
}

#[derive(Clone, SerJson)]
pub struct UserSummary {
    pub id: UserId,
    #[nserde(rename = "userName")]
    pub username: String,
    #[nserde(rename = "displayName")]
    pub display_name: String,
    #[nserde(rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    pub verified: bool,
}

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct FollowRelation {
    #[nserde(rename = "followerId")]
    pub follower_id: UserId,
    #[nserde(rename = "followingId")]
    pub following_id: UserId,
    #[nserde(rename = "createdAt")]
    pub created_at: Timestamp,
}

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct ChatMessage {
    pub id: MessageId,
    #[nserde(rename = "senderId")]
    pub sender_id: UserId,
    #[nserde(rename = "groupId")]
    pub group_id: GroupChatId,
    pub content: String,
    pub timestamp: Timestamp,
    pub edited: bool,
    #[nserde(rename = "replyTo")]
    pub reply_to: Option<MessageId>,
}

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct GroupChat {
    pub id: GroupChatId,
    pub name: String,
    pub description: Option<String>,
    pub members: Vec<UserId>,
    #[nserde(rename = "createdAt")]
    pub created_at: Timestamp,
    #[nserde(rename = "adminId")]
    pub admin_id: UserId,
}

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct Post {
    pub id: PostId,
    #[nserde(rename = "authorId")]
    pub author_id: UserId,
    pub medium: PostMedium,
    pub caption: String,
    #[nserde(rename = "likeCount")]
    pub like_count: u32,
    #[nserde(rename = "createdAt")]
    pub created_at: Timestamp,
    pub tags: Vec<String>,
}

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct PostComment {
    pub id: CommentId,
    #[nserde(rename = "postId")]
    pub post_id: PostId,
    #[nserde(rename = "authorId")]
    pub author_id: UserId,
    pub text: String,
    pub timestamp: Timestamp,
    pub likes: u32,
    #[nserde(rename = "replyTo")]
    pub reply_to: Option<CommentId>,
}

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct Notification {
    pub id: NotificationId,
    #[nserde(rename = "userId")]
    pub user_id: UserId,
    pub kind: NotificationKind,
    #[nserde(rename = "sourceId")]
    pub source_id: UserId,
    #[nserde(rename = "referenceId")]
    pub reference_id: PostId,
    pub message: String,
    pub read: bool,
    pub timestamp: Timestamp,
}

#[derive(Clone, DeBin, SerBin, DeJson, SerJson)]
pub struct Database {
    pub users: Vec<User>,
    pub posts: Vec<Post>,
    #[nserde(rename = "postComments")]
    pub comments: Vec<PostComment>,
    #[nserde(rename = "groupChats")]
    pub group_chats: Vec<GroupChat>,
    pub messages: Vec<ChatMessage>,
    pub notifications: Vec<Notification>,
    pub followers: Vec<FollowRelation>,
}

#[derive(Clone, DeJson)]
pub struct CreatePostRequest {
    #[nserde(rename = "authorId")]
    pub author_id: UserId,
    pub medium: PostMedium,
    pub caption: String,
    pub tags: Vec<String>,
}

#[derive(Clone, DeJson)]
pub struct SendMessageRequest {
    #[nserde(rename = "senderId")]
    pub sender_id: UserId,
    #[nserde(rename = "groupId")]
    pub group_id: GroupChatId,
    pub content: String,
    #[nserde(rename = "replyTo")]
    pub reply_to: Option<MessageId>,
}

#[derive(Clone, DeJson)]
pub struct AddCommentRequest {
    #[nserde(rename = "postId")]
    pub post_id: PostId,
    #[nserde(rename = "authorId")]
    pub author_id: UserId,
    pub text: String,
    #[nserde(rename = "replyTo")]
    pub reply_to: Option<CommentId>,
}

#[derive(Clone, DeJson)]
pub struct GetFeedRequest {
    #[nserde(rename = "userId")]
    pub user_id: UserId,
    pub limit: u32,
}

#[derive(Clone, SerJson)]
pub struct FeedResponse {
    pub posts: Vec<Post>,
}

#[derive(Clone, SerJson)]
pub struct ProfileResponse {
    pub user: User,
    pub posts: Vec<Post>,
    pub followers: Vec<UserSummary>,
}

#[derive(Clone, SerJson)]
pub struct UserData {
    pub user: User,
    pub posts: Vec<Post>,
    pub followers: Vec<UserSummary>,
}
