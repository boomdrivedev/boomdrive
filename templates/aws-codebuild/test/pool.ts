// A template as AWS would make it, for one account and region: its
// parameters held to their own rules, its conditions and intrinsics worked
// out. An intrinsic, a type or a pseudo parameter that this reader doesn't know
// fails, so nothing new in a template is passed over in silence.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  type Answer,
  type Asker,
  type Document,
  decide,
  type Named,
  type Question,
  statements,
} from "./policy.ts";

export const ACCOUNT = "111122223333";
export const REGION = "us-west-2";
export const DIGEST = `sha256:${"0a".repeat(32)}`;

export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
export type Table = { [key: string]: Json };

export interface Template {
  Parameters: { [name: string]: Table };
  Rules?: { [name: string]: Table };
  Mappings?: { [name: string]: { [key: string]: Table } };
  Conditions?: Table;
  Resources: { [name: string]: Table };
  Outputs?: { [name: string]: Table };
}

export interface Resource {
  readonly type: string;
  readonly properties: Table;
  /** What stands beside the properties, such as DeletionPolicy. */
  readonly beside: Table;
}

export interface Filled {
  readonly parameters: Table;
  readonly resources: { readonly [name: string]: Resource };
  readonly outputs: { readonly [name: string]: string };
}

const folder = join(import.meta.dir, "..");

export const isTable = (value: unknown): value is Table =>
  typeof value === "object" && value !== null && !Array.isArray(value);

export const table = (value: unknown, what = "this"): Table => {
  if (!isTable(value)) throw new Error(`${what} is no table: ${JSON.stringify(value)}`);
  return value;
};

export const list = (value: unknown, what = "this"): Json[] => {
  if (!Array.isArray(value)) throw new Error(`${what} is no list: ${JSON.stringify(value)}`);
  return value as Json[];
};

export const text = (value: unknown, what = "this"): string => {
  if (typeof value !== "string") throw new Error(`${what} is no text: ${JSON.stringify(value)}`);
  return value;
};

/** What stands at `path`, a key or a place in a list at each step. */
export const at = (value: unknown, ...path: (string | number)[]): Json => {
  let here = value;
  for (const step of path) {
    here = typeof step === "number" ? list(here, `${step}`)[step] : table(here, step)[step];
    if (here === undefined) throw new Error(`nothing stands at ${path.join(".")}`);
  }
  return here as Json;
};

export const load = (file: "pool.yaml" | "run-machine.yaml"): Template =>
  Bun.YAML.parse(readFileSync(join(folder, file), "utf8")) as Template;

/** A value for each parameter that has no default. */
export const POOL: Table = {
  PoolName: "acme-pool",
  System: "linux-x64",
  StarterPrincipals: `arn:aws:iam::${ACCOUNT}:role/builds`,
  ForgeAppId: "12345",
  RegistryRoot: "acme",
  ToolsImage: `registry.example/pool-tools@${DIGEST}`,
  RunImage: `registry.example/pool-run@${DIGEST}`,
};
export const RUN_MACHINE: Table = {
  PoolName: "acme-pool",
  Runner: "linux-x64-java",
  System: "linux-x64",
  RunImage: `registry.example/pool-java@${DIGEST}`,
};
export const NETWORK: Table = {
  Vpc: "vpc-0a1b2c3d",
  Subnets: "subnet-0a1b2c3d,subnet-0a1b2c3e",
  SecurityGroups: "sg-0a1b2c3d",
};

const STACK = `arn:aws:cloudformation:${REGION}:${ACCOUNT}:stack/acme/1234abcd-12ab-34cd-56ef-1234567890ab`;
const NO_VALUE = Symbol("AWS::NoValue");
const PSEUDO: { [name: string]: string | typeof NO_VALUE } = {
  "AWS::AccountId": ACCOUNT,
  "AWS::Region": REGION,
  "AWS::Partition": "aws",
  "AWS::URLSuffix": "amazonaws.com",
  "AWS::StackId": STACK,
  "AWS::NoValue": NO_VALUE,
};

/** Why `value` is not one that the parameter `name` takes, or its value. */
export const parameter = (name: string, rule: Table, value: Json): Json => {
  const refuse = (why: string): never => {
    throw new Error(`${name} refuses ${JSON.stringify(value)}: ${why}`);
  };
  const one = (item: string) => {
    if (rule.AllowedPattern !== undefined) {
      // CloudFormation holds the whole value to the pattern.
      const pattern = new RegExp(`^(?:${text(rule.AllowedPattern)})$`);
      if (!pattern.test(item)) refuse(`the pattern ${rule.AllowedPattern}`);
    }
    if (rule.MinLength !== undefined && item.length < Number(rule.MinLength))
      refuse(`shorter than ${rule.MinLength}`);
    if (rule.MaxLength !== undefined && item.length > Number(rule.MaxLength))
      refuse(`longer than ${rule.MaxLength}`);
    if (rule.AllowedValues !== undefined) {
      const allowed = list(rule.AllowedValues).map(String);
      if (!allowed.includes(item)) refuse(`none of ${allowed.join(", ")}`);
    }
  };
  switch (rule.Type) {
    case "String":
      one(String(value));
      return String(value);
    case "Number": {
      const number = Number(value);
      if (String(value).trim() === "" || Number.isNaN(number)) refuse("no number");
      if (rule.MinValue !== undefined && number < Number(rule.MinValue))
        refuse(`less than ${rule.MinValue}`);
      if (rule.MaxValue !== undefined && number > Number(rule.MaxValue))
        refuse(`more than ${rule.MaxValue}`);
      one(String(value));
      return number;
    }
    case "CommaDelimitedList": {
      const items = String(value)
        .split(",")
        .map((item) => item.trim());
      for (const item of items) one(item);
      return items;
    }
    default:
      throw new Error(`${name} has the type ${rule.Type}, which this reader doesn't know`);
  }
};

const KEYS: { [logical: string]: string } = {
  ChecksKey: "1234abcd-12ab-34cd-56ef-1234567890ab",
  VersionsKey: "0987dcba-21ba-43dc-65fe-0987654321ba",
};

/** What `Ref` and `Fn::GetAtt` `Arn` answer for a resource of each type. */
const identity = (logical: string, type: string, properties: () => Table) => {
  const name = (key: string) => text(properties()[key], `${logical}.${key}`);
  const here = `${REGION}:${ACCOUNT}`;
  switch (type) {
    case "AWS::IAM::Role":
      return {
        ref: () => name("RoleName"),
        arn: () => `arn:aws:iam::${ACCOUNT}:role/${name("RoleName")}`,
      };
    case "AWS::S3::Bucket":
      return { ref: () => name("BucketName"), arn: () => `arn:aws:s3:::${name("BucketName")}` };
    case "AWS::KMS::Key": {
      const id = KEYS[logical];
      if (id === undefined) throw new Error(`this reader knows no key ${logical}`);
      return { ref: () => id, arn: () => `arn:aws:kms:${here}:key/${id}` };
    }
    case "AWS::SecretsManager::Secret": {
      const arn = () => `arn:aws:secretsmanager:${here}:secret:${name("Name")}-a1B2c3`;
      return { ref: arn, arn };
    }
    case "AWS::CodeBuild::Project":
      return {
        ref: () => name("Name"),
        arn: () => `arn:aws:codebuild:${here}:project/${name("Name")}`,
      };
    case "AWS::Logs::LogGroup":
      return {
        ref: () => name("LogGroupName"),
        arn: () => `arn:aws:logs:${here}:log-group:${name("LogGroupName")}:*`,
      };
    case "AWS::StepFunctions::StateMachine": {
      const arn = () => `arn:aws:states:${here}:stateMachine:${name("StateMachineName")}`;
      return { ref: arn, arn };
    }
    default:
      throw new Error(`${logical} is a ${type}, whose name this reader doesn't know`);
  }
};

/** `template` with `given` for its parameters, as AWS would make it. */
export const fill = (template: Template, given: Table): Filled => {
  for (const name of Object.keys(given))
    if (template.Parameters[name] === undefined)
      throw new Error(`the template has no parameter ${name}`);
  const parameters: Table = {};
  for (const [name, rule] of Object.entries(template.Parameters)) {
    const value = given[name] ?? rule.Default;
    if (value === undefined) throw new Error(`${name} has no value and no default`);
    parameters[name] = parameter(name, rule, value);
  }

  const conditions = new Map<string, boolean>();
  const condition = (name: string): boolean => {
    const known = conditions.get(name);
    if (known !== undefined) return known;
    const body = template.Conditions?.[name];
    if (body === undefined) throw new Error(`the template has no condition ${name}`);
    const value = truth(body);
    conditions.set(name, value);
    return value;
  };
  const truth = (body: Json): boolean => {
    const value = work(body);
    if (typeof value !== "boolean") throw new Error(`${JSON.stringify(body)} is no condition`);
    return value;
  };

  const made = (logical: string): Table => {
    const resource = template.Resources[logical];
    if (resource === undefined) throw new Error(`the template has no resource ${logical}`);
    if (resource.Condition !== undefined && !condition(text(resource.Condition)))
      throw new Error(`${logical} is not made, and something refers to it`);
    return resource;
  };
  const named = (logical: string) => {
    const resource = made(logical);
    return identity(logical, text(resource.Type), () => {
      // The name alone, since other properties may refer back.
      const properties = table(resource.Properties, logical);
      const names: Table = {};
      for (const key of ["RoleName", "BucketName", "Name", "LogGroupName", "StateMachineName"])
        if (properties[key] !== undefined) names[key] = work(properties[key]) as Json;
      return names;
    });
  };
  const ref = (name: string): Json | typeof NO_VALUE => {
    const pseudo = PSEUDO[name];
    if (pseudo !== undefined) return pseudo as string;
    if (name.startsWith("AWS::")) throw new Error(`this reader doesn't know ${name}`);
    const value = parameters[name];
    return value === undefined ? named(name).ref() : value;
  };
  const attribute = (logical: string, name: string): string => {
    if (name !== "Arn") throw new Error(`this reader doesn't know ${logical}.${name}`);
    return named(logical).arn();
  };
  const sub = (body: string, also: Table): string =>
    body.replace(/\$\{(!?)([^}]+)\}/g, (_, literal: string, name: string) => {
      if (literal) return `\${${name}}`;
      const own = also[name];
      if (own !== undefined) return String(work(own));
      const [logical, attributed] = name.split(".");
      if (attributed !== undefined) return attribute(logical as string, attributed);
      const value = ref(name);
      if (typeof value !== "string" && typeof value !== "number")
        throw new Error(`\${${name}} is no text`);
      return String(value);
    });

  const work = (value: Json): Json | typeof NO_VALUE => {
    if (Array.isArray(value))
      return value.map(work).filter((item): item is Json => item !== NO_VALUE);
    if (!isTable(value)) return value;
    const keys = Object.keys(value);
    const key = keys[0];
    if (keys.length === 1 && key !== undefined) {
      const body = value[key] as Json;
      const pair = () => list(work(body), key);
      switch (key) {
        case "Ref":
          return ref(text(body, "Ref"));
        case "Condition":
          // A policy's statement has a key of this name too, whose body is a table.
          if (typeof body === "string") return condition(body);
          break;
        case "Fn::GetAtt": {
          const [logical, name] = typeof body === "string" ? body.split(".") : list(body, key);
          return attribute(text(logical), text(name));
        }
        case "Fn::Sub":
          return typeof body === "string"
            ? sub(body, {})
            : sub(text(at(body, 0)), table(at(body, 1)));
        case "Fn::If": {
          const [name, yes, no] = list(body, key);
          return work((condition(text(name)) ? yes : no) as Json);
        }
        case "Fn::Equals": {
          const [one, other] = pair();
          return JSON.stringify(one) === JSON.stringify(other);
        }
        case "Fn::And":
          return list(body, key).every(truth);
        case "Fn::Or":
          return list(body, key).some(truth);
        case "Fn::Not":
          return !truth(at(body, 0));
        case "Fn::Join": {
          const [between, items] = pair();
          return list(items, key).map(String).join(text(between));
        }
        case "Fn::Split": {
          const [between, whole] = pair();
          return text(whole).split(text(between));
        }
        case "Fn::FindInMap": {
          const [map, row, column] = pair().map(String) as [string, string, string];
          return at(template.Mappings, map, row, column);
        }
        default:
          if (key.startsWith("Fn::")) throw new Error(`this reader doesn't know ${key}`);
      }
    }
    const worked: Table = {};
    for (const [name, item] of Object.entries(value)) {
      if (name.startsWith("Fn::")) throw new Error(`${name} stands beside other keys`);
      const done = work(item);
      if (done !== NO_VALUE) worked[name] = done as Json;
    }
    return worked;
  };

  for (const [name, rule] of Object.entries(template.Rules ?? {})) {
    if (rule.RuleCondition !== undefined && !truth(rule.RuleCondition)) continue;
    for (const assertion of list(rule.Assertions, name))
      if (!truth(at(assertion, "Assert")))
        throw new Error(`the rule ${name} fails: ${at(assertion, "AssertDescription")}`);
  }

  const resources: { [name: string]: Resource } = {};
  for (const [logical, resource] of Object.entries(template.Resources)) {
    const { Type, Properties, Condition, Metadata, ...beside } = resource;
    if (Condition !== undefined && !condition(text(Condition))) continue;
    for (const on of [beside.DependsOn ?? []].flat()) made(text(on, "DependsOn"));
    resources[logical] = {
      type: text(Type),
      properties: table(work(Properties ?? {}), logical),
      beside: Metadata === undefined ? beside : { ...beside, Metadata },
    };
  }
  const outputs: { [name: string]: string } = {};
  for (const [name, output] of Object.entries(template.Outputs ?? {})) {
    if (output.Condition !== undefined && !condition(text(output.Condition))) continue;
    outputs[name] = text(work(at(output, "Value")), name);
  }
  return { parameters, resources, outputs };
};

/** The resources of `type`, each by its logical name. */
export const ofType = (filled: Filled, type: string): [string, Resource][] =>
  Object.entries(filled.resources).filter(([, resource]) => resource.type === type);

/** The one resource of `type` whose property `key` is `name`. */
export const resource = (filled: Filled, type: string, key: string, name: string): Table => {
  const found = ofType(filled, type).filter(([, { properties }]) => properties[key] === name);
  if (found.length !== 1) throw new Error(`${found.length} of ${type} have ${key} ${name}`);
  return (found[0] as [string, Resource])[1].properties;
};
export const project = (filled: Filled, name: string) =>
  resource(filled, "AWS::CodeBuild::Project", "Name", name);
export const door = (filled: Filled, name: string) =>
  resource(filled, "AWS::StepFunctions::StateMachine", "StateMachineName", name);
export const role = (filled: Filled, name: string) =>
  resource(filled, "AWS::IAM::Role", "RoleName", name);

/** A project's variables, each by its name. */
export const variables = (properties: Table): { [name: string]: string } => {
  const found: { [name: string]: string } = {};
  for (const item of list(at(properties, "Environment", "EnvironmentVariables"))) {
    const variable = table(item);
    if (variable.Type !== "PLAINTEXT") throw new Error(`${variable.Name} is ${variable.Type}`);
    found[text(variable.Name)] = text(variable.Value);
  }
  return found;
};

/** The state of a door that starts its project. */
export const start = (properties: Table): Table => {
  const states = table(at(properties, "Definition", "States"));
  const first = text(at(properties, "Definition", "StartAt"));
  if (Object.keys(states).join() !== first) throw new Error("a door has more than one state");
  return table(states[first]);
};

/**
 * What a door gives CodeBuild for `input`, as Step Functions fills the
 * parameters: a key that ends in `.$` takes what its path finds, and a path
 * that finds nothing fails the state.
 */
export const given = (properties: Table, input: { readonly [key: string]: string }): Table => {
  const fillIn = (value: Json): Json => {
    if (Array.isArray(value)) return value.map(fillIn);
    if (!isTable(value)) return value;
    return Object.fromEntries(
      Object.entries(value).map(([key, item]) => {
        if (!key.endsWith(".$")) return [key, fillIn(item)];
        const path = /^\$\.([A-Z0-9_]+)$/.exec(text(item));
        if (path === null) throw new Error(`this reader doesn't know the path ${item}`);
        const found = input[path[1] as string];
        if (found === undefined) throw new Error(`the path ${item} finds nothing`);
        return [key.slice(0, -2), found];
      }),
    );
  };
  return table(fillIn(at(start(properties), "Parameters")));
};

export const arn = {
  role: (name: string) => `arn:aws:iam::${ACCOUNT}:role/${name}`,
  project: (name: string) => `arn:aws:codebuild:${REGION}:${ACCOUNT}:project/${name}`,
  build: (name: string, id = "5f0c1a2b-0000-4000-8000-00000000000a") =>
    `arn:aws:codebuild:${REGION}:${ACCOUNT}:build/${name}:${id}`,
  door: (name: string) => `arn:aws:states:${REGION}:${ACCOUNT}:stateMachine:${name}`,
  execution: (name: string, id: string) =>
    `arn:aws:states:${REGION}:${ACCOUNT}:execution:${name}:${id}`,
  bucket: (pool: string) => `arn:aws:s3:::${pool}-${ACCOUNT}-${REGION}`,
  key: (logical: "ChecksKey" | "VersionsKey") =>
    `arn:aws:kms:${REGION}:${ACCOUNT}:key/${KEYS[logical]}`,
  secret: (pool: string) =>
    `arn:aws:secretsmanager:${REGION}:${ACCOUNT}:secret:${pool}/forge-app-a1B2c3`,
  repository: (path: string, account = ACCOUNT) =>
    `arn:aws:ecr:${REGION}:${account}:repository/${path}`,
  log: (name: string) =>
    `arn:aws:logs:${REGION}:${ACCOUNT}:log-group:/aws/codebuild/${name}:log-stream:x`,
};

/** A policy that allows every act on every thing. */
export const EVERYTHING: Document = {
  Version: "2012-10-17",
  Statement: [{ Effect: "Allow", Action: "*", Resource: "*" }],
};

/** An administrator of the account, who is no role of the pool. */
export const ADMINISTRATOR: Asker = {
  arn: arn.role("administrator"),
  policies: [EVERYTHING],
};

/** The policies of the things of `filled`, each with what it covers. */
const things = (filled: Filled): Named[] => {
  const found: Named[] = [];
  for (const [, { properties }] of ofType(filled, "AWS::S3::BucketPolicy")) {
    const bucket = `arn:aws:s3:::${text(properties.Bucket)}`;
    found.push({
      covers: (thing) => thing === bucket || thing.startsWith(`${bucket}/`),
      document: properties.PolicyDocument as unknown as Document,
    });
  }
  for (const [logical, { properties }] of ofType(filled, "AWS::KMS::Key")) {
    const key = arn.key(logical as "ChecksKey" | "VersionsKey");
    found.push({
      covers: (thing) => thing === key,
      document: properties.KeyPolicy as unknown as Document,
      alone: true,
    });
  }
  for (const [, { properties }] of ofType(filled, "AWS::SecretsManager::ResourcePolicy")) {
    const secret = text(properties.SecretId);
    found.push({
      covers: (thing) => thing === secret,
      document: properties.ResourcePolicy as unknown as Document,
    });
  }
  return found;
};

/** The role `name` of `filled`, with the managed policies `managed`, each by its ARN. */
export const asker = (
  filled: Filled,
  name: string,
  managed: { readonly [arn: string]: Document } = {},
): Asker => {
  const properties = role(filled, name);
  const policies = list(properties.Policies ?? []).map(
    (policy) => at(policy, "PolicyDocument") as unknown as Document,
  );
  for (const [, beside] of ofType(filled, "AWS::IAM::RolePolicy"))
    if (beside.properties.RoleName === name)
      policies.push(beside.properties.PolicyDocument as unknown as Document);
  for (const [, shared] of ofType(filled, "AWS::IAM::Policy"))
    if (list(shared.properties.Roles).includes(name))
      policies.push(shared.properties.PolicyDocument as unknown as Document);
  const find = (policy: Json): Document => {
    const document = managed[text(policy)];
    if (document === undefined) throw new Error(`the test gives no policy ${policy}`);
    return document;
  };
  for (const policy of list(properties.ManagedPolicyArns ?? [])) policies.push(find(policy));
  const asking: Asker = { arn: arn.role(name), policies };
  return properties.PermissionsBoundary === undefined
    ? asking
    : { ...asking, boundary: find(properties.PermissionsBoundary) };
};

/** What AWS would answer `who` for `question` in the pool `filled`. */
export const may = (filled: Filled, who: Asker, question: Question): Answer =>
  decide(who, question, things(filled));

/** Every statement of the pool's roles, for a test that reads them all. */
export const allStatements = (filled: Filled, name: string) =>
  asker(filled, name).policies.flatMap(statements);
