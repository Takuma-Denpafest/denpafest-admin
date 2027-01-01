import { expect, test } from "vitest";
import { formatSize } from "./size";

test("大きさに合う単位で表す", () => {
  expect(formatSize(0n)).toBe("0 KB");
  expect(formatSize(1n)).toBe("1 KB");
  expect(formatSize(350n * 1024n)).toBe("350 KB");
  expect(formatSize(1024n * 1024n)).toBe("1.0 MB");
  expect(formatSize(1024 * 1024 - 1)).toBe("1.0 MB");
  expect(formatSize(1023.2 * 1024)).toBe("1.0 MB");
  expect(formatSize(3.44 * 1024 ** 2)).toBe("3.4 MB");
  expect(formatSize(120n * 1024n ** 2n)).toBe("120 MB");
  expect(formatSize(2.5 * 1024 ** 3)).toBe("2.5 GB");
});
