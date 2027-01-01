//! 本物のPostgreSQLを使い、HTTPの入口からDBまで通す。

#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "テストの準備の失敗は、その場で止めてよい"
)]

mod audit;
mod booth;
mod bus;
mod event;
mod festival;
mod festival_day;
mod image;
mod karaoke;
mod login;
mod news;
mod restore_images;
mod sponsor;
mod status;
mod storage;
mod support;
mod sync;
mod unused_images;
