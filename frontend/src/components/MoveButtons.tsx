import { ArrowDownIcon, ArrowUpIcon } from "lucide-react";
import { Button } from "@/components/ui/button";

type Props = { name: string; index: number; count: number; onMove: (to: number) => void };

/** 一覧の行を1つずつ動かすボタン */
export function MoveButtons({ name, index, count, onMove }: Props) {
  return (
    <>
      <Button
        type="button"
        variant="ghost"
        size="icon"
        className="@max-2xl:size-10"
        aria-label={`${name}を上へ`}
        disabled={index === 0}
        onClick={() => onMove(index - 1)}
      >
        <ArrowUpIcon />
      </Button>
      <Button
        type="button"
        variant="ghost"
        size="icon"
        className="@max-2xl:size-10"
        aria-label={`${name}を下へ`}
        disabled={index === count - 1}
        onClick={() => onMove(index + 1)}
      >
        <ArrowDownIcon />
      </Button>
    </>
  );
}
