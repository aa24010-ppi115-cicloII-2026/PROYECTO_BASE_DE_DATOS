export function accountName(value: string): string {
  const name = value.trim().toLowerCase();
  if (!/^[a-z0-9_-]{3,32}$/.test(name)) throw new Error('El usuario debe tener de 3 a 32 letras sin tildes, números, guiones o guiones bajos.');
  return name;
}

export function personalPassword(value: string, confirmation: string): string {
  if (value !== confirmation) throw new Error('Las contraseñas nuevas no coinciden.');
  if (Array.from(value).length < 12) throw new Error('Elige una contraseña de al menos 12 caracteres. Puede ser una frase.');
  if (new TextEncoder().encode(value).length > 128 || /[\u0000-\u001f\u007f-\u009f]/u.test(value)) throw new Error('La contraseña debe ocupar como máximo 128 bytes y no contener saltos de línea ni caracteres de control.');
  return value;
}
