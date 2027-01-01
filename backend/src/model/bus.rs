use jiff::civil::Time;
use uuid::Uuid;

use super::FestivalDay;

/// バスの路線。便も、この版番号でまとめて守る。下書きはなく、あれば公開する。
#[derive(Debug, toasty::Model)]
pub struct BusRoute {
    /// 年度に1路線だけなので、年度のIDをそのまま使う
    #[key]
    pub id: Uuid,

    pub name: String,
    /// 停留所の名前。通る順
    pub outbound_stops: Vec<String>,
    pub inbound_stops: Vec<String>,

    #[has_many]
    pub trips: toasty::Deferred<Vec<BusTrip>>,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}

/// バスの1便
#[derive(Debug, toasty::Model)]
pub struct BusTrip {
    #[key]
    pub id: Uuid,

    #[index]
    pub bus_route_id: Uuid,
    #[belongs_to]
    pub bus_route: toasty::Deferred<BusRoute>,

    #[index]
    pub festival_day_id: Uuid,
    #[belongs_to]
    pub festival_day: toasty::Deferred<FestivalDay>,

    pub direction: BusDirection,
    /// 停留所と同じ順、同じ数
    pub times: Vec<Time>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
pub enum BusDirection {
    /// 往路
    Outbound,
    /// 復路
    Inbound,
}
