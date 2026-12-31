import { describeError } from "@/api/errors";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";

type Props = { error: unknown; onRetry?: () => void; retrying?: boolean };

export function ErrorAlert({ error, onRetry, retrying }: Props) {
  return (
    <Alert variant="destructive">
      <AlertDescription className="flex flex-col items-start gap-3">
        {describeError(error).message}
        {onRetry && (
          <Button variant="outline" size="sm" disabled={retrying} onClick={onRetry}>
            再試行
          </Button>
        )}
      </AlertDescription>
    </Alert>
  );
}
