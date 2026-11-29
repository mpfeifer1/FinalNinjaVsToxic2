package com.nitrome.engine_specific
{
   import flash.display.MovieClip;
   
   public class ForceField extends EncounterBlock
   {
      
      public var state:int;
      
      public const ACTIVE:int = 2;
      
      public const INACTIVE:int = 1;
      
      public function ForceField(param1:MovieClip, param2:Game)
      {
         super(param1,param2);
         force_field = true;
         if(param2.alert_state == param2.INACTIVE)
         {
            this.state = this.INACTIVE;
            block = false;
            (param1 as MovieClip).gotoAndStop("inactive");
         }
         else if(param2.alert_state == param2.ACTIVE)
         {
            this.state = this.ACTIVE;
            block = true;
            (param1 as MovieClip).gotoAndStop("active");
         }
      }
      
      override public function alert() : void
      {
         this.state = this.ACTIVE;
         (mc as MovieClip).gotoAndPlay("activate");
         block = true;
      }
      
      override public function unpause() : void
      {
         if(g.alert_state == g.INACTIVE)
         {
            (mc as MovieClip).gotoAndStop("inactive");
         }
         else if(g.alert_state == g.ACTIVE)
         {
            (mc as MovieClip).gotoAndStop("active");
         }
      }
      
      override public function standdown() : void
      {
         this.state = this.INACTIVE;
         (mc as MovieClip).gotoAndPlay("deactivate");
         block = false;
      }
   }
}

