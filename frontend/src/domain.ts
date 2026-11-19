export type Role = 'administrador' | 'vendedor' | 'lectura';
export type Unit = 'unidad' | 'bolsa' | 'metro' | 'libra' | 'galon';
export interface User { usuario: string; rol: Role; activo: boolean }
export interface Session { token: string; usuario: User; expira_en_segundos: number }
export interface Product { _id: string; _rev: string; codigo: string; descripcion: string; unidad: Unit; precio_centavos: number; stock_minimo_milesimas: number; activo: boolean }
export interface Stock { saldo_milesimas: number; entradas_milesimas: number; salidas_milesimas: number; alerta_stock_minimo: boolean; cantidad_movimientos: number }
export interface Movement { _id: string; clase: string; cantidad_milesimas: number; unidad: Unit; motivo: string; observacion: string; actor_id: string; creado_en: string }
export interface QuoteLine { codigo: string; descripcion: string; unidad: Unit; cantidad_milesimas: number; precio_unitario_centavos: number; subtotal_centavos: number }
export interface Quote { _id: string; creado_en: string; valida_hasta: string; total_centavos: number; lineas: QuoteLine[]; actor_id: string }

export const money = (cents: number) => new Intl.NumberFormat('es-SV', { style: 'currency', currency: 'USD' }).format(cents / 100);
export const quantity = (mills: number) => new Intl.NumberFormat('es-SV', { maximumFractionDigits: 3 }).format(mills / 1000);
export const date = (value: string) => new Intl.DateTimeFormat('es-SV', { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value));
export function decimal(value: string, places: number, max: number, positive = false): number {
  const raw = value.trim().replace(',', '.');
  if (!new RegExp(`^\\d+(?:\\.\\d{1,${places}})?$`).test(raw)) throw new Error(`Escribe un número con un máximo de ${places} decimales.`);
  const [whole, fraction = ''] = raw.split('.');
  const result = BigInt(whole) * (10n ** BigInt(places)) + BigInt(fraction.padEnd(places, '0'));
  if (result > BigInt(max) || result < (positive ? 1n : 0n)) throw new Error('La cantidad está fuera del rango permitido.');
  return Number(result);
}
export function units(value: string, unit: Unit, positive = true): number {
  const result = decimal(value, 3, 1_000_000_000, positive);
  if (['unidad', 'bolsa'].includes(unit) && result % 1000 !== 0) throw new Error('Las bolsas y unidades requieren cantidades enteras.');
  return result;
}
export function subtotal(mills: number, cents: number): number {
  return Number((BigInt(mills) * BigInt(cents) + 500n) / 1000n);
}
export const escape = (value: unknown): string => String(value ?? '').replace(/[&<>"']/g, char => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[char]!);
