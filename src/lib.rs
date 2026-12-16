//! ARA 971 · Materiais por IA — triagem simulada e rotulada de
//! candidatos fictícios: score por regras de brinquedo, fronteira de
//! Pareto e incerteza declarada. Só stdlib: nenhuma crate externa,
//! nenhuma rede (o servidor escuta apenas em 127.0.0.1), nenhuma IA
//! de verdade e nenhuma descoberta real de materiais.

pub mod grafico;
pub mod json;
pub mod materiais;
pub mod web;
