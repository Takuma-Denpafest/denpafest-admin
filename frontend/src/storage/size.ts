const units = ["KB", "MB", "GB", "TB"];

/** バイト数を、有効数字2〜3桁の読みやすい単位にする。1KB未満は切り上げる。 */
export function formatSize(bytes: bigint | number) {
  let size = Number(bytes) / 1024;
  let unit = 0;
  // 切り上げると1024になるものは、次の単位で表す。
  while (Math.ceil(size) >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }
  const text = size >= 10 || unit === 0 ? Math.ceil(size) : size.toFixed(1);
  return `${text} ${units[unit]}`;
}
