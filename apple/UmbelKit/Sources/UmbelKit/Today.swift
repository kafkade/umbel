import Foundation

/// Today and the actions on it (contracts/core-api.md "Today", "Actions").
extension UmbelKit {
    public func today() throws(UmbelKitError) -> TodayList {
        let now = clockNow()
        return try call { try $0.today(now: now) }
    }

    /// Snoozes a plan until a day (`YYYY-MM-DD`) after today.
    @discardableResult
    public func snooze(_ planId: String, until: String) throws(UmbelKitError) -> Outcome {
        let now = clockNow()
        return try call { try $0.snooze(planId: planId, until: until, now: now) }
    }

    @discardableResult
    public func skip(_ planId: String, reason: String? = nil) throws(UmbelKitError) -> Outcome {
        let now = clockNow()
        return try call { try $0.skip(planId: planId, reason: reason, now: now) }
    }

    /// Withdraws every event of an outcome in one transaction.
    public func undo(_ outcome: Outcome) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.undo(eventIds: outcome.eventIds, now: now) }
    }
}

extension UmbelKit {
    /// A watering check-in: the soil, any symptoms, and for "dry enough" the watering too.
    @discardableResult
    public func checkIn(_ planId: String, soil: Soil, symptoms: [Symptom] = []) throws(UmbelKitError) -> Outcome {
        let now = clockNow()
        return try call {
            try $0.checkIn(planId: planId, soil: soil, symptoms: symptoms, waterNow: soil == .dryEnough, now: now)
        }
    }

    /// Care other than watering, done.
    @discardableResult
    public func done(_ planId: String, feed: Feed? = nil) throws(UmbelKitError) -> Outcome {
        let now = clockNow()
        return try call { try $0.done(planId: planId, feed: feed, now: now) }
    }
}

extension UmbelKit {
    /// The schedule a check-in would give, recording nothing.
    public func previewCheckIn(_ planId: String, soil: Soil, symptoms: [Symptom] = []) throws(UmbelKitError) -> Schedule {
        let now = clockNow()
        return try call { try $0.previewCheckIn(planId: planId, soil: soil, symptoms: symptoms, now: now) }
    }
}
