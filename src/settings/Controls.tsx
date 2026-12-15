// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { useEffect, useRef, type ReactNode } from "react";
import type { LucideIcon } from "lucide-react";

export function Row({
  icon: Icon,
  label,
  description,
  children,
}: {
  icon: LucideIcon;
  label: ReactNode;
  description?: string;
  children: ReactNode;
}) {
  return (
    <div className="pref-row">
      <Icon className="row-icon" size={19} aria-hidden="true" />
      <div className="row-copy">
        <div>{label}</div>
        {description && <p>{description}</p>}
      </div>
      <div className="row-control">{children}</div>
    </div>
  );
}

export function Switch({
  label,
  on,
  change,
  disabled = false,
}: {
  label: string;
  on: boolean;
  change: (value: boolean) => void;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-label={label}
      aria-checked={on}
      disabled={disabled}
      className="fl-switch"
      onClick={() => change(!on)}
    >
      <span />
    </button>
  );
}

export function Dialog({
  title,
  close,
  children,
}: {
  title: string;
  close: () => void;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = ref.current!;
    dialog.showModal();
    dialog.querySelector<HTMLElement>("[data-default]")?.focus();
    return () => dialog.close();
  }, []);
  return (
    <dialog
      ref={ref}
      className="fl-dialog"
      aria-label={title}
      onCancel={(event) => {
        event.preventDefault();
        close();
      }}
    >
      <h2>{title}</h2>
      {children}
    </dialog>
  );
}
