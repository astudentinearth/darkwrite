// biome-ignore-all lint/suspicious/noExplicitAny: variadic functions, tuples
/**
 * Removes the first parameter of given function type.
 */
export type OmitFirstParameter<Func extends (...args: any[]) => any> =
  Func extends (first: any, ...rest: infer Rest) => infer Return
    ? (...args: Rest) => Return
    : never;

/** Gets the last argument from a function signature. */
export type GetLastArg<Func extends (...args: any[]) => any> =
  Parameters<Func> extends [...unknown[], infer Last] ? Last : never;

/**
 * Defines a predicate function that takes a value type and any number of additional arguments.
 * @template ValueType type of the value parameter (`unknown` by default)
 * @template ArgsType a tuple containing any additional parameters. (none by default)
 */
export type Predicate<ValueType = unknown, ArgsType extends any[] = []> = (
  value: ValueType,
  ...args: ArgsType
) => boolean;

export type IndexedPredicate<ValueType = unknown> = Predicate<
  ValueType,
  [index: number]
>;

export type Promisfy<Type> = [Type] extends [Promise<Awaited<Type>>]
  ? Type
  : Promise<Type>;

export type PromisfyFunction<Func extends (...args: any[]) => any> = (
  ...args: Parameters<Func>
) => Promisfy<ReturnType<Func>>;

export type ExcludeFunctions<Obj extends { [key: string]: any }> = {
  // biome-ignore lint/complexity/noBannedTypes: we don't care what function it is
  [Key in keyof Obj]: Obj[Key] extends Function ? never : Key;
};

export type KeysExceptFunctions<T extends { [key: string]: any }> =
  ExcludeFunctions<T>[keyof T];

/** @deprecated this is not an option this is a result */
export type Optional<T, E extends Error = Error> =
  | { result: T; error?: undefined }
  | { error: E };

export type DeepPartial<T> = {
  [P in keyof T]?: T[P] extends object ? DeepPartial<T[P]> : T[P];
};

export function isNotUndefined<T>(value: T | undefined): value is T {
  return value !== undefined;
}

/** Use this for fields where you know some values this string can be, so these
 * options show up in IDE autocomplete when you are working. */
export type LooseString<T extends string> = T | (string & {}); // this trick prevents typescript from short circuiting to string
