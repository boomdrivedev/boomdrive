// One question of IAM's: may this role do this act on this thing, with these
// values? A denial anywhere wins. Then an allowance is needed, in the role's
// own policies or in the thing's policy where that names the role, and a
// boundary narrows both. A key's own policy must allow the act too, or hand it
// to the account. What this reader doesn't know fails, and is never passed over.

export type Values = { readonly [key: string]: string };
type Words = string | readonly string[];

export interface Statement {
  readonly Sid?: string;
  readonly Effect: "Allow" | "Deny";
  readonly Principal?: "*" | { readonly [kind: string]: Words };
  readonly Action?: Words;
  readonly NotAction?: Words;
  readonly Resource?: Words;
  readonly NotResource?: Words;
  readonly Condition?: { readonly [operator: string]: { readonly [key: string]: Words } };
}

export interface Document {
  readonly Version: "2012-10-17";
  readonly Statement: Statement | readonly Statement[];
}

export interface Question {
  readonly act: string;
  readonly thing: string;
  readonly values?: Values;
}

export interface Asker {
  readonly arn: string;
  readonly policies: readonly Document[];
  readonly boundary?: Document;
}

/** A thing's own policy. `alone` is a key's, which no other policy replaces. */
export interface Named {
  readonly covers: (thing: string) => boolean;
  readonly document: Document;
  readonly alone?: boolean;
}

export type Answer = "allowed" | "refused";

const words = (value: Words | undefined): readonly string[] =>
  value === undefined ? [] : typeof value === "string" ? [value] : value;

export const statements = (document: Document): readonly Statement[] => {
  if (document.Version !== "2012-10-17")
    throw new Error(`a policy of the version ${document.Version} knows no variables`);
  const found = document.Statement;
  return Array.isArray(found) ? found : [found as Statement];
};

const literal = (value: string) => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/**
 * Whether `value` is one that `pattern` matches. A `*` or a `?` of the pattern is a
 * wildcard, and one that a variable's value holds is not. A pattern with a
 * variable that has no value matches nothing.
 */
export const matches = (pattern: string, value: string, values: Values, anyCase = false) => {
  let expression = "";
  let rest = pattern;
  while (rest !== "") {
    const variable = /^\$\{([^}]+)\}/.exec(rest);
    if (variable !== null) {
      const given = values[variable[1] as string];
      if (given === undefined) return false;
      expression += literal(given);
      rest = rest.slice(variable[0].length);
      continue;
    }
    const letter = rest[0] as string;
    expression += letter === "*" ? "[^]*" : letter === "?" ? "[^]" : literal(letter);
    rest = rest.slice(1);
  }
  return new RegExp(`^${expression}$`, anyCase ? "i" : "").test(value);
};

/** Whether two ARNs match, each of their six parts by itself. */
const arnMatches = (pattern: string, value: string, values: Values) => {
  const parts = (whole: string) => {
    const all = whole.split(":");
    return [...all.slice(0, 5), all.slice(5).join(":")];
  };
  // A variable holds colons of its own, so no part of a pattern may have one.
  if (pattern.includes("${")) throw new Error(`this reader takes no variable in ${pattern}`);
  const [one, other] = [parts(pattern), parts(value)];
  return one.every((part, place) => matches(part, other[place] as string, values));
};

type Operator = (value: string | undefined, wanted: readonly string[], values: Values) => boolean;
const is =
  (one: (wanted: string, value: string, values: Values) => boolean): Operator =>
  (value, wanted, values) =>
    value !== undefined && wanted.some((item) => one(item, value, values));
const isNot =
  (one: (wanted: string, value: string, values: Values) => boolean): Operator =>
  (value, wanted, values) =>
    value === undefined || !wanted.some((item) => one(item, value, values));
const same = (wanted: string, value: string) => wanted === value;

const OPERATORS: { readonly [name: string]: Operator } = {
  StringEquals: is(same),
  StringNotEquals: isNot(same),
  StringLike: is(matches),
  StringNotLike: isNot(matches),
  ArnEquals: is(arnMatches),
  ArnLike: is(arnMatches),
  ArnNotEquals: isNot(arnMatches),
  ArnNotLike: isNot(arnMatches),
  Bool: is((wanted, value) => wanted.toLowerCase() === value.toLowerCase()),
  Null: (value, wanted) => wanted.includes(String(value === undefined)),
};

const holds = (statement: Statement, values: Values) =>
  Object.entries(statement.Condition ?? {}).every(([name, keys]) => {
    const operator = OPERATORS[name];
    if (operator === undefined) throw new Error(`this reader doesn't know the operator ${name}`);
    return Object.entries(keys).every(([key, wanted]) =>
      operator(values[key], words(wanted), values),
    );
  });

/** Whether `statement` speaks of `question`, whoever asks it. */
const speaks = (statement: Statement, { act, thing }: Question, values: Values) => {
  const { Action, NotAction, Resource, NotResource } = statement;
  if ((Action === undefined) === (NotAction === undefined))
    throw new Error(`the statement ${statement.Sid} has not one of Action and NotAction`);
  const acts = words(Action ?? NotAction).some((item) => matches(item, act, {}, true));
  if (acts !== (Action !== undefined)) return false;
  if (Resource !== undefined || NotResource !== undefined) {
    const on = words(Resource ?? NotResource).some((item) => matches(item, thing, values));
    if (on !== (Resource !== undefined)) return false;
  }
  return holds(statement, values);
};

const account = (arn: string) => `${arn.split(":").slice(0, 5).join(":")}:root`;

/** How the statement's principal names `who`: itself, as one of the account, or not. */
const names = (statement: Statement, who: string): "itself" | "account" | "no" => {
  const { Principal } = statement;
  if (Principal === undefined) throw new Error(`the statement ${statement.Sid} names nobody`);
  if (Principal === "*") return "itself";
  const named = words(Principal.AWS);
  if (named.includes(who) || named.includes("*")) return "itself";
  return named.includes(account(who)) ? "account" : "no";
};

export const decide = (who: Asker, question: Question, things: readonly Named[]): Answer => {
  const values: Values = {
    "aws:SecureTransport": "true",
    "aws:PrincipalArn": who.arn,
    ...question.values,
  };
  const own = who.policies.flatMap(statements);
  const boundary = who.boundary === undefined ? undefined : statements(who.boundary);
  const covering = things.filter(({ covers }) => covers(question.thing));
  const theirs = covering.flatMap(({ document }) => statements(document));
  const said = (effect: Statement["Effect"], from: readonly Statement[]) =>
    from.filter((one) => one.Effect === effect && speaks(one, question, values));

  if (said("Deny", [...own, ...(boundary ?? [])]).length > 0) return "refused";
  if (said("Deny", theirs).some((one) => names(one, who.arn) !== "no")) return "refused";
  if (boundary !== undefined && said("Allow", boundary).length === 0) return "refused";

  const allowed = said("Allow", theirs).map((one) => names(one, who.arn));
  if (allowed.includes("itself")) return "allowed";
  if (said("Allow", own).length === 0) return "refused";
  const alone = covering.some((thing) => thing.alone);
  return !alone || allowed.includes("account") ? "allowed" : "refused";
};

/** Whether the trust policy `document` lets `principal` take the role. */
export const takes = (
  document: Document,
  principal: { readonly kind: "AWS" | "Service"; readonly name: string },
  values: Values = {},
): Answer => {
  const speaking = statements(document).filter((one) => {
    if (!words(one.Action).includes("sts:AssumeRole"))
      throw new Error(`a trust policy allows ${words(one.Action).join(", ")}`);
    const { Principal } = one;
    if (Principal === undefined) throw new Error("a trust policy names nobody");
    const named = Principal === "*" || words(Principal[principal.kind]).includes(principal.name);
    return named && holds(one, values);
  });
  if (speaking.some((one) => one.Effect === "Deny")) return "refused";
  return speaking.length > 0 ? "allowed" : "refused";
};
