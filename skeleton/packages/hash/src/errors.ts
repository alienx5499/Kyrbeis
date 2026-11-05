export type HashErrorCode =
  | "FloatNotAllowed"
  | "IntegerOutOfRange"
  | "InvalidDocumentId"
  | "DataOnDelete"
  | "MissingDataOnPut"
  | "DuplicateKeyAfterNormalization"
  | "InvalidString";

/** Raised by `canonicalPreimage` when an input cannot be hashed. */
export class HashError extends Error {
  readonly code: HashErrorCode;

  constructor(code: HashErrorCode, message?: string) {
    super(message ?? code);
    this.name = "HashError";
    this.code = code;
  }
}
