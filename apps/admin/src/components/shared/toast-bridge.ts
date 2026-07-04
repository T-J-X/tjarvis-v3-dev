import { toast } from "sonner";

type ToastOptions = {
  description?: string;
  action?: {
    label: string;
    onClick: () => void;
  };
  duration?: number;
};

export const ToastBridge = {
  success(title: string, options?: ToastOptions) {
    toast.success(title, {
      description: options?.description,
      action: options?.action,
      duration: options?.duration ?? 4000,
    });
  },

  error(title: string, options?: ToastOptions) {
    toast.error(title, {
      description: options?.description,
      action: options?.action,
      duration: options?.duration ?? 6000,
    });
  },

  warning(title: string, options?: ToastOptions) {
    toast.warning(title, {
      description: options?.description,
      action: options?.action,
      duration: options?.duration ?? 5000,
    });
  },

  info(title: string, options?: ToastOptions) {
    toast.info(title, {
      description: options?.description,
      action: options?.action,
      duration: options?.duration ?? 4000,
    });
  },

  promise<T>(
    promise: Promise<T> | (() => Promise<T>),
    {
      loading = "Loading...",
      success = "Success",
      error = "An error occurred",
    }: {
      loading?: string;
      success?: string | ((data: T) => string);
      error?: string | ((err: unknown) => string);
    }
  ) {
    return toast.promise(promise, {
      loading,
      success,
      error,
    });
  },
};
