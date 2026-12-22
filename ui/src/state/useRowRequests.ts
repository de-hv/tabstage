import { useEffect, useRef } from 'react';

/** Something the keyboard asks the row or the detail of an item to do. */
export interface RowRequest {
  action: 'rename' | 'icon';
  id: string;
  /** The sidebar row, or the title in the detail when the sidebar is collapsed. */
  where: 'sidebar' | 'detail';
}

const EVENT = 'tabstage:row-request';

export function requestRow(request: RowRequest) {
  window.dispatchEvent(new CustomEvent<RowRequest>(EVENT, { detail: request }));
}

interface Handlers {
  rename: () => void;
  icon: () => void;
}

/** Runs `handlers` when the keyboard asks to rename or change the icon of item `id`, shown at `where`. */
export function useRowRequests(id: string, where: RowRequest['where'], handlers: Handlers) {
  const latest = useRef(handlers);
  latest.current = handlers;
  useEffect(() => {
    const onRequest = (event: Event) => {
      const { detail } = event as CustomEvent<RowRequest>;
      if (detail.id !== id || detail.where !== where) return;
      latest.current[detail.action]();
    };
    window.addEventListener(EVENT, onRequest);
    return () => window.removeEventListener(EVENT, onRequest);
  }, [id, where]);
}
