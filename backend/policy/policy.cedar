// どのルールにも当てはまらない操作は、すべて拒否される。

// 実行委員はすべて操作できる
permit (principal, action, resource)
when { principal.isAdmin };

// 団体は自分のデータだけを見て、編集できる
permit (principal, action in Action::"useOwnData", resource)
when { resource in principal };

// 確定した年度は、実行委員も変更できない
@reason("festival_locked")
forbid (principal, action in Action::"change", resource is Festival)
when { resource.locked };

@reason("festival_locked")
forbid (principal, action in Action::"change", resource is Organization)
when { resource.festival.locked };
