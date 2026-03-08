use musli::{Decode, Encode};
#[derive(Clone, Decode, Encode)]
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

#[derive(Clone, Decode, Encode)]
pub enum NotificationKind {
    Like,
    Comment,
    Follow,
    Mention,
}

#[derive(Clone, Decode, Encode)]
pub struct Timestamp {
    pub ms: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Decode, Encode)]
#[musli(transparent)]
pub struct UserId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Decode, Encode)]
#[musli(transparent)]
pub struct PostId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Decode, Encode)]
#[musli(transparent)]
pub struct CommentId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Decode, Encode)]
#[musli(transparent)]
pub struct GroupChatId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Decode, Encode)]
#[musli(transparent)]
pub struct MessageId(pub u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Decode, Encode)]
#[musli(transparent)]
pub struct NotificationId(pub u64);
#[derive(Clone, Decode, Encode)]
pub struct User {
    pub id: UserId,
    #[musli(Text, name = "userName")]
    pub username: String,
    #[musli(Text, name = "displayName")]
    pub display_name: String,
    pub bio: Option<String>,
    #[musli(Text, name = "avatarUrl")]
    pub avatar_url: Option<String>,
    #[musli(Text, name = "createdAt")]
    pub created_at: Timestamp,
    #[musli(Text, name = "followerCount")]
    pub follower_count: u32,
    #[musli(Text, name = "followingCount")]
    pub following_count: u32,
    pub verified: bool,
    pub email: Option<String>,
}

#[derive(Clone, Encode)]
pub struct UserSummary {
    pub id: UserId,
    #[musli(Text, name = "userName")]
    pub username: String,
    #[musli(Text, name = "displayName")]
    pub display_name: String,
    #[musli(Text, name = "avatarUrl")]
    pub avatar_url: Option<String>,
    pub verified: bool,
}

#[derive(Clone, Decode, Encode)]
pub struct FollowRelation {
    #[musli(Text, name = "followerId")]
    pub follower_id: UserId,
    #[musli(Text, name = "followingId")]
    pub following_id: UserId,
    #[musli(Text, name = "createdAt")]
    pub created_at: Timestamp,
}

#[derive(Clone, Decode, Encode)]
pub struct ChatMessage {
    pub id: MessageId,
    #[musli(Text, name = "senderId")]
    pub sender_id: UserId,
    #[musli(Text, name = "groupId")]
    pub group_id: GroupChatId,
    pub content: String,
    pub timestamp: Timestamp,
    pub edited: bool,
    #[musli(Text, name = "replyTo")]
    pub reply_to: Option<MessageId>,
}

#[derive(Clone, Decode, Encode)]
pub struct GroupChat {
    pub id: GroupChatId,
    pub name: String,
    pub description: Option<String>,
    pub members: Vec<UserId>,
    #[musli(Text, name = "createdAt")]
    pub created_at: Timestamp,
    #[musli(Text, name = "adminId")]
    pub admin_id: UserId,
}

#[derive(Clone, Decode, Encode)]
pub struct Post {
    pub id: PostId,
    #[musli(Text, name = "authorId")]
    pub author_id: UserId,
    pub medium: PostMedium,
    pub caption: String,
    #[musli(Text, name = "likeCount")]
    pub like_count: u32,
    #[musli(Text, name = "createdAt")]
    pub created_at: Timestamp,
    pub tags: Vec<String>,
}

#[derive(Clone, Decode, Encode)]
pub struct PostComment {
    pub id: CommentId,
    #[musli(Text, name = "postId")]
    pub post_id: PostId,
    #[musli(Text, name = "authorId")]
    pub author_id: UserId,
    pub text: String,
    pub timestamp: Timestamp,
    pub likes: u32,
    #[musli(Text, name = "replyTo")]
    pub reply_to: Option<CommentId>,
}

#[derive(Clone, Decode, Encode)]
pub struct Notification {
    pub id: NotificationId,
    #[musli(Text, name = "userId")]
    pub user_id: UserId,
    pub kind: NotificationKind,
    #[musli(Text, name = "sourceId")]
    pub source_id: UserId,
    #[musli(Text, name = "referenceId")]
    pub reference_id: PostId,
    pub message: String,
    pub read: bool,
    pub timestamp: Timestamp,
}

#[derive(Clone, Decode, Encode)]
pub struct Database {
    pub users: Vec<User>,
    pub posts: Vec<Post>,
    #[musli(Text, name = "postComments")]
    pub comments: Vec<PostComment>,
    #[musli(Text, name = "groupChats")]
    pub group_chats: Vec<GroupChat>,
    pub messages: Vec<ChatMessage>,
    pub notifications: Vec<Notification>,
    pub followers: Vec<FollowRelation>,
}

#[derive(Clone, Decode)]
pub struct CreatePostRequest {
    #[musli(Text, name = "authorId")]
    pub author_id: UserId,
    pub medium: PostMedium,
    pub caption: String,
    pub tags: Vec<String>,
}

#[derive(Clone, Decode)]
pub struct SendMessageRequest {
    #[musli(Text, name = "senderId")]
    pub sender_id: UserId,
    #[musli(Text, name = "groupId")]
    pub group_id: GroupChatId,
    pub content: String,
    #[musli(Text, name = "replyTo")]
    pub reply_to: Option<MessageId>,
}

#[derive(Clone, Decode)]
pub struct AddCommentRequest {
    #[musli(Text, name = "postId")]
    pub post_id: PostId,
    #[musli(Text, name = "authorId")]
    pub author_id: UserId,
    pub text: String,
    #[musli(Text, name = "replyTo")]
    pub reply_to: Option<CommentId>,
}

#[derive(Clone, Decode)]
pub struct GetFeedRequest {
    #[musli(Text, name = "userId")]
    pub user_id: UserId,
    pub limit: u32,
}

#[derive(Clone, Encode)]
pub struct FeedResponse {
    pub posts: Vec<Post>,
}

#[derive(Clone, Encode)]
pub struct ProfileResponse {
    pub user: User,
    pub posts: Vec<Post>,
    pub followers: Vec<UserSummary>,
}

#[derive(Clone, Encode)]
pub struct UserData {
    pub user: User,
    pub posts: Vec<Post>,
    pub followers: Vec<UserSummary>,
}
