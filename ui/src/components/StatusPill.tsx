import * as Select from '@radix-ui/react-select';
import { Check, Settings2 } from 'lucide-react';
import type { CSSProperties } from 'react';

import type { Color, Status } from '../api/types';
import { profileColor } from '../lib/profileColors';

/** A status's color as a round dot; grey for "No status". */
export function StatusDot({ color }: { color: Color | undefined }) {
  return (
    <span
      className="status-dot"
      data-none={color === undefined || undefined}
      style={color === undefined ? undefined : ({ '--lane': profileColor(color) } as CSSProperties)}
      aria-hidden="true"
    />
  );
}

/** A status's dot and name; "No status" for none. */
export function StatusPill({ name, color }: { name: string; color?: Color }) {
  return (
    <span className="status-pill">
      <StatusDot color={color} />
      <span className="status-pill__name">{name}</span>
    </span>
  );
}

interface PickerProps {
  statuses: Status[];
  /** The current status; `undefined` is "No status". */
  value: Status | undefined;
  onChange: (status: string | null) => void;
  onEditStatuses: () => void;
}

/** Select values that are not statuses. */
const NONE = '__none';
const EDIT = '__edit';

/** The status of a ticket as a button that opens the list of statuses (a listbox, with typeahead). */
export function StatusPicker({ statuses, value, onChange, onEditStatuses }: PickerProps) {
  return (
    <Select.Root
      value={value?.id ?? NONE}
      onValueChange={(next) => {
        if (next === EDIT) onEditStatuses();
        else onChange(next === NONE ? null : next);
      }}
    >
      <Select.Trigger
        className="field field--editable"
        aria-label={`Status: ${value?.name ?? 'No status'}`}
      >
        <StatusDot color={value?.color} />
        {value?.name ?? 'No status'}
        <Select.Icon className="muted" aria-hidden="true">
          ▾
        </Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Content className="menu select__content" position="popper" align="start" sideOffset={4} collisionPadding={8}>
          <Select.Viewport>
            {statuses.map((status) => (
              <Select.Item key={status.id} value={status.id} className="menu__item">
                <StatusDot color={status.color} />
                <Select.ItemText>
                  <span className="menu__item-label">{status.name}</span>
                </Select.ItemText>
                <Select.ItemIndicator className="menu__chevron">
                  <Check className="icon" aria-hidden="true" />
                </Select.ItemIndicator>
              </Select.Item>
            ))}
            <Select.Item value={NONE} className="menu__item">
              <StatusDot color={undefined} />
              <Select.ItemText>No status</Select.ItemText>
              <Select.ItemIndicator className="menu__chevron">
                <Check className="icon" aria-hidden="true" />
              </Select.ItemIndicator>
            </Select.Item>
            <Select.Separator className="separator" />
            <Select.Item value={EDIT} className="menu__item">
              <Settings2 className="icon" aria-hidden="true" />
              <Select.ItemText>Edit statuses…</Select.ItemText>
            </Select.Item>
          </Select.Viewport>
        </Select.Content>
      </Select.Portal>
    </Select.Root>
  );
}
