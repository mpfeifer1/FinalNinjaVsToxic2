package com.nitrome.game
{
   import flash.events.MouseEvent;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol116")]
   public class LevelChooserButton extends SimpleButton
   {
      
      public static const up_col:int = 4485631;
      
      public static const over_col:int = 16580718;
      
      public var level_num:TextField;
      
      private var active:Boolean;
      
      private var id:int;
      
      public var num:String;
      
      public function LevelChooserButton()
      {
         super();
         this.id = int(name.slice(6));
         if(NitromeGame.getLevelUnlocked(this.id))
         {
            this.active = true;
            useHandCursor = true;
         }
         else
         {
            this.active = false;
            useHandCursor = false;
         }
         this.updateGraphic();
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         if(this.active)
         {
            NitromeGame.selected_level = this.id;
            Score.value = 0;
            if(this.id == 1)
            {
               NitromeGame.timeline.tt.doTween("story");
            }
            else
            {
               NitromeGame.timeline.tt.doTween("game");
            }
         }
         this.updateGraphic();
      }
      
      override protected function updateGraphic() : void
      {
         var _loc1_:String = null;
         if(this.active)
         {
            if(over)
            {
               this.level_num.textColor = over_col;
            }
            else
            {
               this.level_num.textColor = up_col;
            }
            _loc1_ = String(this.id);
            if(this.id < 10)
            {
               _loc1_ = "0" + _loc1_;
            }
            this.level_num.text = _loc1_;
         }
         else
         {
            this.level_num.text = "??";
         }
      }
   }
}

