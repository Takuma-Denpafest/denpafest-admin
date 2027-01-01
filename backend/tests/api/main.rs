//! 本物のPostgreSQLを使い、HTTPの入口からDBまで通す。

#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "テストの準備の失敗は、その場で止めてよい"
)]

mod audit;
mod booth;
mod event;
mod festival;
mod festival_day;
mod image;
mod login;
mod news;
mod status;
mod storage;
mod support;
mod sync;
