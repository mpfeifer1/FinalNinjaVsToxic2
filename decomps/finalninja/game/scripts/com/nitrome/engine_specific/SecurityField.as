package com.nitrome.engine_specific
{
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class SecurityField extends EncounterBlock
   {
      
      public var state:int;
      
      public const ACTIVE:int = 2;
      
      public const INACTIVE:int = 1;
      
      public function SecurityField(param1:Sprite, param2:Game)
      {
         super(param1,param2);
         if(param2.alert_state == param2.INACTIVE)
         {
            this.state = this.INACTIVE;
            (param1 as MovieClip).gotoAndStop("inactive");
         }
         else if(param2.alert_state == param2.ACTIVE)
         {
            this.state = this.ACTIVE;
            (param1 as MovieClip).gotoAndStop("active");
         }
      }
      
      override public function alert() : void
      {
         this.state = this.ACTIVE;
         (mc as MovieClip).gotoAndStop("active");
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
         (mc as MovieClip).gotoAndStop("inactive");
      }
   }
}

