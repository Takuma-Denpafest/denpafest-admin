import { Toast as ToastPrimitive } from "@base-ui/react/toast";

import { cn } from "cn";
import { buttonVariants } from "@/components/ui/button";

/** この中で `useToast` を使える。お知らせは、画面の下の保存のボタンに重ならない位置に出す。 */
function ToastProvider({ children, ...props }: ToastPrimitive.Provider.Props) {
  return (
    <ToastPrimitive.Provider limit={1} {...props}>
      {children}
      <ToastPrimitive.Portal>
        <ToastPrimitive.Viewport
          data-slot="toast-viewport"
          className="fixed inset-x-4 bottom-28 z-50 mx-auto max-w-sm outline-none sm:right-6 sm:bottom-20 sm:left-auto sm:mx-0 sm:w-80 print:hidden"
        >
          <Toasts />
        </ToastPrimitive.Viewport>
      </ToastPrimitive.Portal>
    </ToastPrimitive.Provider>
  );
}

function Toasts() {
  const { toasts } = ToastPrimitive.useToastManager();
  return toasts.map((toast) => (
    <ToastPrimitive.Root
      key={toast.id}
      toast={toast}
      data-slot="toast"
      className="absolute inset-x-0 bottom-0 rounded-lg border bg-popover text-popover-foreground shadow-lg transition-opacity data-ending-style:opacity-0 data-limited:hidden data-starting-style:opacity-0"
    >
      <ToastPrimitive.Content className="flex items-center gap-3 py-2 pr-2 pl-4">
        <ToastPrimitive.Title className="mr-auto text-sm" />
        <ToastPrimitive.Action className={cn(buttonVariants({ variant: "outline", size: "sm" }))} />
      </ToastPrimitive.Content>
    </ToastPrimitive.Root>
  ));
}

const useToast = ToastPrimitive.useToastManager;

export { ToastProvider, useToast };
