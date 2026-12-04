import type { NomParams } from '@/backend/generated/NomParams';
import type { StatModel } from '@/backend/generated/StatModel';
import type { Unit } from './scaled-input';

/** One editable number: label key under `pedagogy.export.params.`. */
export interface Field<M> {
  key: string;
  unit: Unit;
  get: (m: M) => number;
  set: (m: M, v: number) => M;
  negative?: boolean | undefined;
}

function param<K extends keyof StatModel['params']>(key: string, prop: K, unit: Unit): Field<StatModel> {
  return {
    key,
    unit,
    get: (m) => m.params[prop] as number,
    set: (m, v) => ({ ...m, params: { ...m.params, [prop]: v } }),
  };
}

function scenario<K extends keyof StatModel['scenario']>(key: string, prop: K): Field<StatModel> {
  return {
    key,
    unit: 'ratio',
    negative: true,
    get: (m) => m.scenario[prop] as number,
    set: (m, v) => ({ ...m, scenario: { ...m.scenario, [prop]: v } }),
  };
}

export const STAT_FIELDS: Field<StatModel>[] = [
  param('tdSize', 'tdSize', 'int'),
  param('tpSize', 'tpSize', 'int'),
  param('appSize', 'appSize', 'int'),
  param('internshipSize', 'internshipSize', 'int'),
  param('studentsPerSupervisor', 'studentsPerSupervisor', 'int'),
  param('amphiCapacity', 'amphiCapacity', 'int'),
  param('openingThreshold', 'openingThreshold', 'int'),
  param('vacShareMax', 'vacShareMaxPpm', 'ratio'),
  param('sessionRate', 'sessionRateCents', 'money'),
  param('sessionsPerWeek', 'sessionsPerWeek', 'int'),
  param('hoursPerWeek', 'hoursPerWeek', 'hours'),
  param('s1Key', 's1KeyPpm', 'ratio'),
  param('surveillanceRate', 'surveillanceRateCents', 'money'),
  param('otherCharges', 'otherChargesPpm', 'ratio'),
  scenario('headcountVar', 'headcountVarPpm'),
  scenario('vacShare', 'vacSharePpm'),
  scenario('rateVar', 'rateVarPpm'),
  scenario('internshipVar', 'internshipVarPpm'),
  scenario('sizeVar', 'sizeVarPpm'),
  scenario('rasRate', 'rasRatePpm'),
];

function nom<K extends keyof NomParams>(key: string, prop: K, unit: Unit): Field<NomParams> {
  return { key, unit, get: (p) => p[prop] as number, set: (p, v) => ({ ...p, [prop]: v }) };
}

export const NOM_FIELDS: Field<NomParams>[] = [
  nom('monthsPaid', 'monthsPaid', 'int'),
  nom('charges', 'chargesPpm', 'ratio'),
  nom('hoursPerDay', 'hoursPerDay', 'hours'),
  nom('weeksPerMonth', 'weeksPerMonth', 'int'),
  nom('fullTimeDays', 'fullTimeDays', 'int'),
  nom('serviceMonths', 'serviceMonths', 'int'),
  nom('defaultRate', 'defaultRateCents', 'money'),
  nom('overtimeRate', 'overtimeRateCents', 'money'),
  nom('underService', 'underServicePpm', 'ratio'),
  nom('overtimeThreshold', 'overtimeThresholdPpm', 'ratio'),
  nom('targetPerm', 'targetPermPpm', 'ratio'),
  nom('semestersPerYear', 'semestersPerYear', 'int'),
  nom('oddSalaryShare', 'oddSalarySharePpm', 'ratio'),
  nom('rasRate', 'rasRatePpm', 'ratio'),
  nom('tuition', 'tuitionCents', 'money'),
];
