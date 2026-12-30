import Foundation

/// A plant's plans, pins, changes and rhythm chart (contracts/core-api.md "Schedule and
/// history").
extension UmbelKit {
    public func plans(_ plantId: String) throws(UmbelKitError) -> [PlanInfo] {
        try call { try $0.plans(plantId: plantId) }
    }

    /// A plan's schedule; `nil` while it's off.
    public func schedule(_ planId: String) throws(UmbelKitError) -> Schedule? {
        let now = clockNow()
        return try call { try $0.schedule(planId: planId, now: now) }
    }

    /// Pins a plan to every `days` days; `nil` returns watering to learning.
    public func pinSchedule(_ planId: String, days: UInt32?) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.pinSchedule(planId: planId, days: days, now: now) }
    }

    @discardableResult
    public func recordChange(_ plantId: String, _ what: ChangeKind) throws(UmbelKitError) -> Outcome {
        let now = clockNow()
        return try call { try $0.recordChange(plantId: plantId, what: what, now: now) }
    }

    public func rhythmChart(_ plantId: String, days: UInt32 = 42) throws(UmbelKitError) -> DryingChart {
        let now = clockNow()
        return try call { try $0.rhythmChart(plantId: plantId, days: days, now: now) }
    }
}

extension UmbelKit {
    /// Seasons on or off for every plan of a plant.
    public func setSeasonal(_ plantId: String, _ on: Bool) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.setSeasonal(plantId: plantId, on: on, now: now) }
    }

    /// Feeding (and later turning, misting) on or off for a plant.
    public func setTaskActive(_ plantId: String, _ task: CareTask, _ on: Bool) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.setTaskActive(plantId: plantId, task: task, on: on, now: now) }
    }
}
