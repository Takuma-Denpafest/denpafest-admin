//! 開発用の見本データを入れ、実行委員のパスワードを表示する。
//!
//! 本番の実行ファイルに含めないように、例として置く。画面と同じAPIを通すので、
//! 入力の検査に通り、監査ログも残る。

use std::io::Cursor;

use anyhow::{Context, bail};
use axum::{Router, body::Body};
use clap::Parser;
use denpafest_admin::{
    bucket::Bucket,
    change::Actor,
    config::{Cli, Config},
    db,
    error::AppError,
    festival,
    images::ImageStore,
    proto::denpafest::admin::v1::ErrorReason,
    publish::Publisher,
};
use http::{HeaderValue, Request, header};
use http_body_util::BodyExt;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const YEAR: i32 = 2027;
/// `mise run storage:up` が作る、R2の代わりのバケット
const SYNC_BUCKET: &str = "dev";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut config = Cli::parse().config;
    // サーバーを通さずに呼ぶので、接続元はヘッダーで伝える。
    config.trust_forwarded_for = true;
    let mut db = db::connect(&config.database_url).await?;

    // 途中で止まって半端に残らないように、写真の保存先を先に確かめる。
    let bucket = Bucket::from(&config.images);
    if let Err(error) = bucket.check("images/connection-test").await {
        bail!("image storage is unavailable: {}", bucket.describe(&error));
    }

    let created = festival::create(
        &mut db,
        &config.secret_key,
        Uuid::now_v7(),
        YEAR,
        1,
        "開発用の電波祭",
        &Actor::default(),
    )
    .await;
    let is_new = match created {
        Ok(_) => true,
        Err(AppError::InvalidInput {
            reason: ErrorReason::AlreadyExists,
            ..
        }) => false,
        Err(error) => return Err(error.into()),
    };

    let password = festival::admin_password(&mut db, &config.secret_key).await?;
    let images = ImageStore::new(bucket);
    let publisher = Publisher::new(db.clone(), config.secret_key.clone(), images.clone())?;
    let app = denpafest_admin::http::app(db, &config, &images, &publisher)?;
    let admin = Admin::log_in(app, &password).await?;

    // 手で作ったデータがあるときは、混ぜない。
    if admin.is_empty().await? {
        add_samples(&admin).await?;
        if is_new {
            start_publishing(&admin, &config).await?;
        }
        eprintln!("added sample data to {YEAR}");
    } else {
        eprintln!("{YEAR} already has data, so no sample data was added");
    }
    eprintln!("admin password (organization passwords are shown in the admin app):");
    println!("{password}");
    Ok(())
}

struct Booth {
    name: &'static str,
    description: &'static str,
    location: Option<usize>,
    published: bool,
    /// 開催日の番号、開始、終了
    sessions: &'static [(usize, &'static str, &'static str)],
    /// 名前、価格、説明、写真の有無
    menu: &'static [(&'static str, i32, &'static str, bool)],
    /// 見本の写真の幅と高さ
    images: &'static [(u32, u32)],
}

struct Event {
    title: &'static str,
    description: &'static str,
    /// [`ORGANIZATIONS`] の番号
    organization: usize,
    location: Option<usize>,
    published: bool,
    /// 開催日の番号、開始、終了
    sessions: &'static [(usize, &'static str, &'static str)],
    images: &'static [(u32, u32)],
}

struct News {
    title: &'static str,
    body: &'static str,
    /// [`ORGANIZATIONS`] の番号。実行委員会なら空
    organization: Option<usize>,
    important: bool,
    published: bool,
    images: &'static [(u32, u32)],
}

const DAYS: [(&str, &str, &str); 2] = [
    ("2027-11-06", "10:00", "16:00"),
    ("2027-11-07", "10:00", "15:00"),
];

/// 1日目だけに入れる。時刻、内容、色
const TIMETABLE: [(&str, &str, &str); 4] = [
    ("09:45", "開会式", "#f2c14e"),
    ("10:00", "開場", "#7fb685"),
    ("13:00", "軽音ライブ", "#6c9bd2"),
    ("16:00", "閉場", "#d9776c"),
];

const LOCATIONS: [&str; 6] = [
    "中庭",
    "正門前",
    "体育館",
    "1号館 101教室",
    "1号館 203教室",
    "図書館前",
];

/// 初めの8件が、[`BOOTHS`] の出展を1つずつ持つ。
const ORGANIZATIONS: [(&str, &str); 10] = [
    ("2年3組", "COMMERCIAL"),
    ("3年1組", "COMMERCIAL"),
    ("テニス部", "COMMERCIAL"),
    ("科学部", "NON_COMMERCIAL"),
    ("美術部", "NON_COMMERCIAL"),
    ("地域の歴史と文化を調べて記録する研究会", "NON_COMMERCIAL"),
    ("1年2組", "COMMERCIAL"),
    ("野球部", "NON_COMMERCIAL"),
    // 出展がまだない
    ("1年1組", "COMMERCIAL"),
    ("軽音楽部", "NO_BOOTH"),
];

/// 公開、下書き、場所や営業時間の未定、長い名前など、画面の見え方が変わるものをそろえる。
const BOOTHS: [Booth; 8] = [
    Booth {
        name: "たこ焼き",
        description: "外はカリッと、中はとろっと。\n注文を受けてから焼きます。",
        location: Some(0),
        published: true,
        sessions: &[(0, "10:00", "15:30"), (1, "10:00", "14:30")],
        menu: &[
            ("6個入り", 400, "ソースとマヨネーズ", true),
            ("8個入り", 500, "", true),
            ("ねぎ追加", 50, "", false),
        ],
        images: &[(1600, 1200), (900, 1200), (1600, 900)],
    },
    Booth {
        name: "クレープ",
        description: "手作りの生地で包みます。",
        location: Some(1),
        published: true,
        // 1日を2回に分ける
        sessions: &[(0, "10:00", "12:00"), (0, "13:00", "15:00")],
        menu: &[("いちご", 450, "", true), ("チョコバナナ", 450, "", false)],
        images: &[(1200, 1200)],
    },
    Booth {
        name: "フランクフルト",
        description: "",
        location: Some(0),
        published: true,
        sessions: &[(0, "10:00", "16:00"), (1, "10:00", "15:00")],
        menu: &[("フランクフルト", 250, "", false)],
        images: &[],
    },
    Booth {
        name: "科学実験ショー",
        description: "液体窒素を使った実験を見せます。",
        location: Some(3),
        published: true,
        sessions: &[
            (0, "11:00", "11:40"),
            (0, "14:00", "14:40"),
            (1, "13:00", "13:40"),
        ],
        menu: &[],
        images: &[(1600, 900)],
    },
    Booth {
        name: "作品展示",
        description: "1年間の作品を並べます。",
        // 場所が未定のまま公開
        location: None,
        published: true,
        sessions: &[(0, "10:00", "16:00"), (1, "10:00", "15:00")],
        menu: &[],
        images: &[(900, 1200), (1200, 900)],
    },
    Booth {
        name: "写真と地図でたどる学校のまわりの百年とこれからの町並み",
        description: "",
        location: Some(4),
        published: false,
        sessions: &[(1, "10:00", "15:00")],
        menu: &[],
        images: &[],
    },
    Booth {
        name: "ラムネ",
        description: "",
        location: Some(5),
        published: false,
        // 公開に必要な営業時間がまだない
        sessions: &[],
        menu: &[("ラムネ", 150, "", false)],
        images: &[],
    },
    Booth {
        name: "ストラックアウト",
        description: "",
        location: None,
        published: false,
        sessions: &[],
        menu: &[],
        images: &[],
    },
];

const EVENTS: [Event; 4] = [
    Event {
        title: "軽音ライブ",
        description: "1日目と2日目で、出演するバンドが変わります。",
        organization: 9,
        location: Some(2),
        published: true,
        sessions: &[(0, "13:00", "15:00"), (1, "11:00", "12:30")],
        images: &[(1600, 900)],
    },
    Event {
        title: "部員と対戦",
        description: "",
        organization: 2,
        location: None,
        published: true,
        sessions: &[(0, "10:30", "11:30")],
        images: &[],
    },
    Event {
        title: "学校のまわりを歩きながら昔の地図と今の町並みを見くらべる会",
        description: "歩きやすい靴で来てください。",
        organization: 5,
        location: Some(1),
        published: false,
        sessions: &[(1, "10:00", "11:00"), (1, "13:00", "14:00")],
        images: &[],
    },
    Event {
        title: "アコースティックライブ",
        description: "",
        organization: 9,
        location: None,
        published: false,
        // 公開に必要な日程がまだない
        sessions: &[],
        images: &[],
    },
];

/// 後のものほど新しい。
const NEWS: [News; 4] = [
    News {
        title: "会場の地図を掲示しました",
        body: "正門前と図書館前にあります。",
        organization: None,
        important: false,
        published: true,
        images: &[(1200, 900)],
    },
    News {
        title: "ねぎ追加は2日目から始めます",
        body: "1日目は6個入りと8個入りだけを販売します。",
        organization: Some(0),
        important: false,
        published: true,
        images: &[],
    },
    News {
        title: "出演順を変えました",
        body: "",
        organization: Some(9),
        important: false,
        published: false,
        images: &[],
    },
    News {
        title: "雨のときは中庭の出展を体育館に移します",
        body: "当日の朝8時に決めて、このページでお知らせします。",
        organization: None,
        important: true,
        published: true,
        images: &[],
    },
];

struct Sponsor {
    name: &'static str,
    url: &'static str,
    business: &'static str,
    /// バナーと、企業からのメッセージの有無
    has_message: bool,
    published: bool,
}

const SPONSORS: [Sponsor; 3] = [
    Sponsor {
        name: "見本電機株式会社",
        url: "https://example.com/",
        business: "電子部品の設計と製造",
        has_message: true,
        published: true,
    },
    Sponsor {
        name: "見本商店",
        url: "",
        business: "",
        has_message: false,
        published: true,
    },
    Sponsor {
        name: "見本ソフトウェア合同会社",
        url: "https://example.com/software",
        business: "業務用アプリの開発",
        has_message: false,
        published: false,
    },
];

/// 曲名、アーティスト、歌う人
type Song = (&'static str, &'static str, &'static [&'static str]);

/// 開始、終了、曲。休憩なら曲は空
const KARAOKE: [(&str, &str, Option<Song>); 4] = [
    (
        "13:00",
        "13:05",
        Some(("見本の歌", "見本バンド", &["見本 花子"])),
    ),
    (
        "13:05",
        "13:10",
        Some((
            "みんなの歌",
            "見本合唱団",
            &["見本 一郎", "見本 二郎", "見本 三郎"],
        )),
    ),
    ("13:10", "13:20", None),
    (
        "13:20",
        "13:25",
        Some(("最後の歌", "見本バンド", &["見本 太郎"])),
    ),
];

const OUTBOUND: [[&str; 3]; 2] = [["09:00", "09:08", "09:20"], ["11:00", "11:08", "11:20"]];
const INBOUND: [[&str; 3]; 2] = [["12:00", "12:12", "12:20"], ["16:10", "16:22", "16:30"]];

async fn add_samples(admin: &Admin) -> anyhow::Result<()> {
    let info = admin.call("FestivalService/GetFestival", json!({})).await?;
    let mut content = info["content"].clone();
    content["theme"] = json!("つながる");
    content["themeDescription"] = json!("学校とまちをつなぐ2日間にします。");
    content["greetingStudent"] = json!("見本の挨拶です。\nぜひお越しください。");
    let body = json!({ "version": info["version"], "content": content });
    admin.call("FestivalService/UpdateFestival", body).await?;

    let mut days = Vec::new();
    for (date, opens_at, closes_at) in DAYS {
        let timetable: Vec<_> = TIMETABLE
            .iter()
            .filter(|_| days.is_empty())
            .map(|(starts_at, label, color)| {
                json!({ "startsAt": starts_at, "label": label, "color": color })
            })
            .collect();
        let content = json!({
            "date": date,
            "opensAt": opens_at,
            "closesAt": closes_at,
            "timetable": timetable,
        });
        days.push(
            admin
                .create(
                    "FestivalDayService/CreateFestivalDay",
                    json!({ "content": content }),
                )
                .await?,
        );
    }
    let mut locations = Vec::new();
    for name in LOCATIONS {
        let body = json!({ "content": { "name": name } });
        locations.push(admin.create("LocationService/CreateLocation", body).await?);
    }
    let mut organizations = Vec::new();
    for (name, kind) in ORGANIZATIONS {
        let body = json!({ "name": name, "type": format!("ORGANIZATION_TYPE_{kind}") });
        organizations.push(
            admin
                .create("OrganizationService/CreateOrganization", body)
                .await?,
        );
    }

    let mut hue = 0;
    let mut upload = async |organization: &str, (width, height)| {
        hue += 1;
        admin
            .upload(organization, sample(width, height, hue)?)
            .await
    };
    let sessions = |sessions: &[(usize, &str, &str)]| -> Vec<_> {
        let session = |(day, starts_at, ends_at): &(usize, &str, &str)| json!({ "festivalDayId": days[*day], "startsAt": starts_at, "endsAt": ends_at });
        sessions.iter().map(session).collect()
    };

    for (organization, booth) in organizations.iter().zip(&BOOTHS) {
        let mut images = Vec::new();
        for size in booth.images {
            images.push(upload(organization, *size).await?);
        }
        let mut menu = Vec::new();
        for (name, price, description, has_image) in booth.menu {
            let image = if *has_image {
                upload(organization, (800, 800)).await?
            } else {
                String::new()
            };
            menu.push(json!({
                "name": name, "price": price, "description": description, "imageId": image,
            }));
        }
        let draft = json!({ "organizationId": organization, "name": booth.name });
        let content = json!({
            "description": booth.description,
            "locationId": booth.location.map(|index| &locations[index]),
            "status": status(booth.published),
            "sessions": sessions(booth.sessions),
            "menu": menu,
            "imageIds": images,
        });
        admin.add("Booth", draft, content).await?;
    }
    for event in &EVENTS {
        let organization = &organizations[event.organization];
        let mut images = Vec::new();
        for size in event.images {
            images.push(upload(organization, *size).await?);
        }
        let draft = json!({ "organizationId": organization, "title": event.title });
        let content = json!({
            "description": event.description,
            "locationId": event.location.map(|index| &locations[index]),
            "status": status(event.published),
            "sessions": sessions(event.sessions),
            "imageIds": images,
        });
        admin.add("Event", draft, content).await?;
    }
    let session = admin.call("AuthService/GetSession", json!({})).await?;
    let own = session["organization"]["id"]
        .as_str()
        .context("organization ID is missing")?;
    for news in &NEWS {
        let organization = news
            .organization
            .map_or(own, |index| organizations[index].as_str());
        let mut images = Vec::new();
        for size in news.images {
            images.push(upload(organization, *size).await?);
        }
        let draft = json!({ "organizationId": organization, "title": news.title });
        let content = json!({
            "body": news.body,
            "important": news.important,
            "status": status(news.published),
            "imageIds": images,
        });
        admin.add("News", draft, content).await?;
    }
    for sponsor in &SPONSORS {
        let (mut banner, mut photo) = (String::new(), String::new());
        if sponsor.has_message {
            banner = upload(own, (1600, 400)).await?;
            photo = upload(own, (900, 900)).await?;
        }
        let text = |text: &'static str| if sponsor.has_message { text } else { "" };
        let content = json!({
            "url": sponsor.url,
            "business": sponsor.business,
            "status": status(sponsor.published),
            "bannerImageId": banner,
            "personName": text("見本 太郎"),
            "personRole": text("代表取締役"),
            "personPhotoId": photo,
            "catch": text("まず手を動かしてみよう"),
            "origin": text("子どものころに、壊れたラジオを直したのが始まりです。"),
            "toStudents": text("失敗をたくさんしてください。"),
        });
        admin
            .add("Sponsor", json!({ "name": sponsor.name }), content)
            .await?;
    }
    add_karaoke(admin, own, &locations[2]).await?;
    add_bus(admin, &days).await
}

async fn add_karaoke(admin: &Admin, organization: &str, location: &str) -> anyhow::Result<()> {
    let entries: Vec<_> = KARAOKE
        .iter()
        .map(|(starts_at, ends_at, song)| {
            let song = song.map(|(title, artist, singers)| {
                json!({ "title": title, "artist": artist, "singers": singers })
            });
            json!({ "startsAt": starts_at, "endsAt": ends_at, "song": song })
        })
        .collect();
    let content = json!({
        "title": "カラオケ大会",
        "description": "飛び入りの参加も歓迎します。",
        "organizationId": organization,
        "locationId": location,
        "date": DAYS[1].0,
        "startsAt": "13:00",
        "endsAt": "14:30",
        "entries": entries,
    });
    let body = json!({ "content": content });
    admin.call("KaraokeService/CreateKaraoke", body).await?;
    Ok(())
}

async fn add_bus(admin: &Admin, days: &[String]) -> anyhow::Result<()> {
    let direction = |stops: [&str; 3], trips: &[[&str; 3]]| {
        let trips: Vec<_> = days
            .iter()
            .flat_map(|day| {
                trips
                    .iter()
                    .map(move |times| json!({ "festivalDayId": day, "times": times }))
            })
            .collect();
        json!({ "stops": stops, "trips": trips })
    };
    let content = json!({
        "name": "シャトルバス",
        "outbound": direction(["駅前", "市役所前", "学校"], &OUTBOUND),
        "inbound": direction(["学校", "市役所前", "駅前"], &INBOUND),
    });
    let body = json!({ "content": content });
    admin.call("BusService/CreateBus", body).await?;
    Ok(())
}

fn status(published: bool) -> &'static str {
    if published {
        "PUBLISH_STATUS_PUBLISHED"
    } else {
        "PUBLISH_STATUS_DRAFT"
    }
}

/// 年度を公開中にし、同期先を手元のバケットにする。
async fn start_publishing(admin: &Admin, config: &Config) -> anyhow::Result<()> {
    let session = admin.call("AuthService/GetSession", json!({})).await?;
    let published = session["festivals"].as_array().is_some_and(|festivals| {
        festivals
            .iter()
            .any(|festival| festival["status"] == "FESTIVAL_STATUS_PUBLISHED")
    });
    let status = admin.call("SyncService/GetSyncStatus", json!({})).await?;
    // 使っている年度や同期先があれば、変えない。
    if published || status["settings"]["bucket"].is_string() {
        return Ok(());
    }
    let destination = json!({
        "version": status["settingsVersion"],
        "endpoint": config.images.image_endpoint,
        "bucket": SYNC_BUCKET,
        "accessKeyId": config.images.image_access_key_id,
        "secretAccessKey": config.images.image_secret_access_key,
    });
    admin
        .call("SyncService/UpdateSyncDestination", destination)
        .await?;
    admin
        .call("FestivalService/PublishFestival", json!({}))
        .await?;
    Ok(())
}

/// ログインした実行委員
struct Admin {
    app: Router,
    cookie: HeaderValue,
}

impl Admin {
    async fn log_in(app: Router, password: &str) -> anyhow::Result<Self> {
        let request = rpc("AuthService/Login", &json!({ "password": password }))?;
        let response = app.clone().oneshot(request).await?;
        let cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|cookie| cookie.to_str().ok()?.split(';').next())
            .context("failed to log in")?;
        let cookie = HeaderValue::from_str(cookie)?;
        Ok(Self { app, cookie })
    }

    async fn is_empty(&self) -> anyhow::Result<bool> {
        for method in [
            "FestivalDayService/ListFestivalDays",
            "LocationService/ListLocations",
            "BoothService/ListBooths",
        ] {
            if self.call(method, json!({})).await?["items"].is_array() {
                return Ok(false);
            }
        }
        let organizations = self
            .call("OrganizationService/ListOrganizations", json!({}))
            .await?;
        // 実行委員会は年度と一緒にできる。
        Ok(organizations["items"].as_array().map_or(0, Vec::len) <= 1)
    }

    /// 作って、IDを返す。
    async fn create(&self, method: &str, mut body: Value) -> anyhow::Result<String> {
        let id = Uuid::now_v7().to_string();
        body["id"] = json!(id);
        self.call(method, body).await?;
        Ok(id)
    }

    /// 下書きを作ってから、残りの内容を保存する。
    async fn add(&self, kind: &str, draft: Value, mut content: Value) -> anyhow::Result<()> {
        for (key, value) in draft.as_object().into_iter().flatten() {
            content[key] = value.clone();
        }
        let id = self
            .create(&format!("{kind}Service/Create{kind}"), draft)
            .await?;
        let created = self
            .call(&format!("{kind}Service/Get{kind}"), json!({ "id": id }))
            .await?;
        let body = json!({ "id": id, "version": created["version"], "content": content });
        self.call(&format!("{kind}Service/Update{kind}"), body)
            .await?;
        Ok(())
    }

    async fn call(&self, method: &str, body: Value) -> anyhow::Result<Value> {
        self.send(rpc(method, &body)?).await
    }

    async fn upload(&self, organization: &str, file: Vec<u8>) -> anyhow::Result<String> {
        let uri = format!("/api/images?year={YEAR}&organization_id={organization}");
        let image = self.send(Request::post(uri).body(file.into())?).await?;
        let id = image["id"].as_str().context("image ID is missing")?;
        Ok(id.to_owned())
    }

    async fn send(&self, mut request: Request<Body>) -> anyhow::Result<Value> {
        let path = request.uri().path().to_owned();
        request
            .headers_mut()
            .insert(header::COOKIE, self.cookie.clone());
        let response = self.app.clone().oneshot(request).await?;
        let status = response.status();
        let body = response.into_body().collect().await?.to_bytes();
        if !status.is_success() {
            bail!("{path} failed: {}", String::from_utf8_lossy(&body));
        }
        Ok(serde_json::from_slice(&body)?)
    }
}

fn rpc(method: &str, body: &Value) -> anyhow::Result<Request<Body>> {
    let request = Request::post(format!("/api/denpafest.admin.v1.{method}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("festival-year", YEAR)
        .header("x-forwarded-for", "127.0.0.1")
        .body(body.to_string().into())?;
    Ok(request)
}

/// 見分けられるように1枚ごとに色を変えた、写真の代わりの模様
fn sample(width: u32, height: u32, number: u16) -> anyhow::Result<Vec<u8>> {
    let color = |shift: f32| (f32::from(number) * 0.9 + shift).sin() * 60.0 + 150.0;
    let base = [color(0.0), color(2.1), color(4.2)];
    let radius = width.min(height) / 3;
    let pixels = RgbImage::from_fn(width, height, |x, y| {
        let (dx, dy) = (x.abs_diff(width / 2), y.abs_diff(height / 2));
        let in_circle = dx * dx + dy * dy < radius * radius;
        let light = if in_circle { 1.2 } else { 0.8 };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "0から255に収まる"
        )]
        Rgb(base.map(|value| (value * light).clamp(0.0, 255.0) as u8))
    });
    let mut file = Cursor::new(Vec::new());
    DynamicImage::from(pixels).write_to(&mut file, ImageFormat::Png)?;
    Ok(file.into_inner())
}
