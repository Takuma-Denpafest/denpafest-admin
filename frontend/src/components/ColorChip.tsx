/** 色の見本 */
export function ColorChip({ color }: { color: string }) {
  return (
    <span
      role="img"
      aria-label={`色 ${color}`}
      title={color}
      className="block size-4 shrink-0 rounded-sm border"
      style={{ backgroundColor: color }}
    />
  );
}
