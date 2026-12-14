// Empty state component.

import { FileX } from "lucide-react";

interface EmptyStateProps {
  icon?: React.ReactNode;
  title: string;
  description?: string;
  action?: React.ReactNode;
  /** Accessible label for the empty state container */
  ariaLabel?: string;
}

export function EmptyState({ icon, title, description, action, ariaLabel }: EmptyStateProps) {
  return (
    <div
      className="flex flex-col items-center justify-center p-8 text-center"
      role="status"
      aria-label={ariaLabel || title}
    >
      <div className="mb-4 rounded-full bg-muted p-4">
        {icon || <FileX className="h-8 w-8 text-muted-foreground" aria-hidden="true" />}
      </div>
      {/* Empty states are serif 19 px with one sentence and one action
          (DESIGN_SYSTEM §6.3). The mark is the only product illustration and
          appears at ≤ 96 px. */}
      <h3 className="type-heading mb-2 text-foreground">{title}</h3>
      {description && (
        <p className="mb-4 max-w-md text-sm text-muted-foreground">{description}</p>
      )}
      {action && <div className="mt-2">{action}</div>}
    </div>
  );
}