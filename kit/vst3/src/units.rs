//! The groups a plugin's settings are in, as VST3 has them: a unit
//! each, for a host that lists the settings as a tree.

use crate::controller::Controller;
use crate::strings::copy_wstring;
use kit::Spec;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;

/// The number a group goes by, made of its path (`Param::path`): it is
/// the same in every build, wherever the group stands among the others.
/// An empty one is the plugin itself.
pub(crate) fn unit_of(path: &str) -> UnitID {
    if path.is_empty() {
        return kRootUnitId;
    }
    let hash = path.bytes().fold(0x811C_9DC5_u32, |hash, b| {
        (hash ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    ((hash & 0x7FFF_FFFF) as UnitID).max(1)
}

// Those there are, each after the one it is in, in the order their
// settings come.
fn paths(spec: &Spec) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for path in spec.rows().map(|p| p.path()) {
        let above = path.split_once('/').map(|(group, _)| group.to_string());
        for path in above.into_iter().chain([path]) {
            if !path.is_empty() && !all.contains(&path) {
                all.push(path);
            }
        }
    }
    all
}

// There are no programs in them, and none is ever picked: they are
// there for their names.
impl IUnitInfoTrait for Controller {
    unsafe fn getUnitCount(&self) -> i32 {
        1 + paths(&self.spec).len() as i32
    }

    unsafe fn getUnitInfo(&self, index: i32, info: *mut UnitInfo) -> tresult {
        let (Ok(at), Some(info)) = (usize::try_from(index), unsafe { info.as_mut() }) else {
            return kInvalidArgument;
        };
        let paths = paths(&self.spec);
        let (id, parent, name) = match at.checked_sub(1).map(|at| paths.get(at)) {
            None => (kRootUnitId, kNoParentUnitId, self.spec.info.name),
            Some(Some(path)) => {
                let (above, name) = path.rsplit_once('/').unwrap_or(("", path));
                (unit_of(path), unit_of(above), name)
            }
            Some(None) => return kInvalidArgument,
        };
        info.id = id;
        info.parentUnitId = parent;
        copy_wstring(name, &mut info.name);
        info.programListId = kNoProgramListId;
        kResultOk
    }

    unsafe fn getProgramListCount(&self) -> i32 {
        0
    }

    unsafe fn getProgramListInfo(&self, _at: i32, _info: *mut ProgramListInfo) -> tresult {
        kResultFalse
    }

    unsafe fn getProgramName(&self, _list: i32, _at: i32, _name: *mut String128) -> tresult {
        kResultFalse
    }

    unsafe fn getProgramInfo(
        &self,
        _list: i32,
        _at: i32,
        _what: Vst::CString,
        _value: *mut String128,
    ) -> tresult {
        kResultFalse
    }

    unsafe fn hasProgramPitchNames(&self, _list: i32, _at: i32) -> tresult {
        kResultFalse
    }

    unsafe fn getProgramPitchName(
        &self,
        _list: i32,
        _at: i32,
        _pitch: i16,
        _name: *mut String128,
    ) -> tresult {
        kResultFalse
    }

    unsafe fn getSelectedUnit(&self) -> UnitID {
        kRootUnitId
    }

    unsafe fn selectUnit(&self, _unit: UnitID) -> tresult {
        kResultOk
    }

    unsafe fn getUnitByBus(
        &self,
        _kind: MediaType,
        _way: BusDirection,
        _bus: i32,
        _channel: i32,
        _unit: *mut UnitID,
    ) -> tresult {
        kResultFalse
    }

    unsafe fn setUnitProgramData(&self, _unit: i32, _at: i32, _data: *mut IBStream) -> tresult {
        kResultFalse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_goes_by_the_same_number_in_every_build() {
        // A host may hold on to these: they are never to change.
        for (group, id) in [
            ("", 0),
            ("Level", 1_096_112_509),
            ("Ceiling", 1_787_823_904),
        ] {
            assert_eq!(unit_of(group), id, "{group}");
        }
    }
}
