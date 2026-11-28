import type { ReactNode } from "react";

export function DialogActions({
  onCancel,
  submitLabel,
  pending,
}: {
  onCancel: () => void;
  submitLabel: string;
  pending: boolean;
}) {
  return (
    <div className="actions">
      <button type="button" className="btn" onClick={onCancel}>
        Cancelar
      </button>
      <button type="submit" className="btn primary" disabled={pending}>
        {submitLabel}
      </button>
    </div>
  );
}

export function FormError({ message }: { message: string | undefined }) {
  return message ? (
    <p role="alert" className="form-error">
      {message}
    </p>
  ) : null;
}

export function Hint({ children }: { children: ReactNode }) {
  return <p className="hint">{children}</p>;
}
