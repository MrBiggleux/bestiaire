// Types communs des diagrammes entité-relation.

/** Table ou vue placée sur un diagramme (position en pixels du plan). */
export interface DiagramNode {
  schema: string;
  name: string;
  kind: 'table' | 'view';
  x: number;
  y: number;
}
